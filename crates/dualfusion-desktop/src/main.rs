mod tray;

use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use dualfusion_desktop::ipc;
use dualfusion_desktop::prefs::{self, FlyoutAnchor};

#[derive(Debug)]
pub enum TrayCmd {
    ToggleWindow,
    ToggleAt(i32, i32),
    OpenPage(String),
    SetAnchor(FlyoutAnchor),
    RefreshUi,
    Quit,
}

struct Cli {
    minimized: bool,
    no_tray: bool,
    anchor: Option<FlyoutAnchor>,
    initial_page: Option<String>,
    socket: PathBuf,
}

fn parse_cli() -> Cli {
    let mut minimized = false;
    let mut no_tray = false;
    let mut anchor = None;
    let mut initial_page = None;
    let mut socket = ipc::default_socket_path();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--minimized" | "--tray" => minimized = true,
            "--no-tray" => no_tray = true,
            "--page" => initial_page = args.next(),
            "--anchor" => {
                if let Some(val) = args.next() {
                    match FlyoutAnchor::parse(&val) {
                        Some(a) => anchor = Some(a),
                        None => {
                            eprintln!(
                                "Unknown anchor: {val} (expected auto, bottom-right, top-right, bottom-left, top-left, bottom-center, top-center, center)"
                            );
                            std::process::exit(2);
                        }
                    }
                }
            }
            "--socket" => {
                if let Some(p) = args.next() {
                    socket = PathBuf::from(p);
                }
            }
            "-v" | "--version" => {
                println!("dualfusion-desktop {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "-h" | "--help" => {
                println!(
                    "Usage: dualfusion-desktop [--minimized] [--anchor POS] [--no-tray] [--socket PATH]\n  \
                     --minimized, --tray   Start minimized in the system tray (~5 MiB idle, pure Rust)\n  \
                     --anchor POS          Flyout anchor: auto (default), bottom-right, top-right, bottom-left, top-left, bottom-center, top-center, center\n  \
                     --no-tray             Launch GTK4 flyout directly without StatusNotifierItem tray\n  \
                     --socket PATH         Custom dualfusiond Unix socket path"
                );
                std::process::exit(0);
            }
            other => {
                eprintln!("Unknown option: {other} (see --help)");
                std::process::exit(2);
            }
        }
    }
    Cli {
        minimized,
        no_tray,
        anchor,
        initial_page,
        socket,
    }
}

fn flyout_binary() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let sibling = dir.join("dualfusion-flyout");
        if sibling.is_file() {
            return sibling;
        }
    }
    PathBuf::from("dualfusion-flyout")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = parse_cli();
    let mut initial_prefs = prefs::load_prefs();
    if let Some(a) = cli.anchor {
        initial_prefs.anchor = a;
        prefs::save_prefs(initial_prefs);
    }

    let flyout_exe = flyout_binary();
    let build_cmd =
        |tray_xy: Option<(i32, i32)>, page: Option<&str>, standalone: bool| -> Command {
            let mut cmd = Command::new(&flyout_exe);
            cmd.arg("--socket").arg(&cli.socket);
            if !standalone {
                cmd.arg("--managed");
            }
            if let Some((x, y)) = tray_xy
                && (x > 0 || y > 0)
            {
                cmd.arg("--tray-xy").arg(format!("{x},{y}"));
            }
            if let Some(p) = page {
                cmd.arg("--page").arg(p);
            }
            cmd
        };

    if cli.no_tray {
        let status = build_cmd(None, cli.initial_page.as_deref(), true).status()?;
        std::process::exit(status.code().unwrap_or(0));
    }

    let prefs_arc = Arc::new(Mutex::new(initial_prefs));
    let (tx, rx) = mpsc::channel::<TrayCmd>();

    if !tray::spawn_tray(cli.socket.clone(), tx, prefs_arc.clone()) {
        // No SNI tray available in this desktop session: run GTK4 flyout directly.
        let status = build_cmd(None, cli.initial_page.as_deref(), true).status()?;
        std::process::exit(status.code().unwrap_or(0));
    }

    let mut child: Option<Child> = None;

    let is_child_alive = |slot: &mut Option<Child>| -> bool {
        if let Some(c) = slot.as_mut() {
            match c.try_wait() {
                Ok(Some(status)) => {
                    *slot = None;
                    if status.code() == Some(42) {
                        std::process::exit(0);
                    }
                    false
                }
                Ok(None) => true,
                Err(_) => {
                    *slot = None;
                    false
                }
            }
        } else {
            false
        }
    };

    let stop_child = |slot: &mut Option<Child>| {
        if let Some(mut c) = slot.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    };

    if !cli.minimized {
        child = build_cmd(None, cli.initial_page.as_deref(), false)
            .spawn()
            .ok();
    }

    loop {
        let cmd = if child.is_some() {
            match rx.recv_timeout(Duration::from_millis(250)) {
                Ok(c) => c,
                Err(RecvTimeoutError::Timeout) => {
                    let _ = is_child_alive(&mut child);
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match rx.recv() {
                Ok(c) => c,
                Err(_) => break,
            }
        };

        let disk_prefs = prefs::load_prefs();
        if let Ok(mut g) = prefs_arc.lock() {
            *g = disk_prefs;
        }

        match cmd {
            TrayCmd::ToggleAt(x, y) => {
                if is_child_alive(&mut child) {
                    stop_child(&mut child);
                } else {
                    child = build_cmd(Some((x, y)), None, false).spawn().ok();
                }
            }
            TrayCmd::ToggleWindow => {
                if is_child_alive(&mut child) {
                    stop_child(&mut child);
                } else {
                    child = build_cmd(None, None, false).spawn().ok();
                }
            }
            TrayCmd::OpenPage(page) => {
                stop_child(&mut child);
                child = build_cmd(None, Some(&page), false).spawn().ok();
            }
            TrayCmd::SetAnchor(next) => {
                if let Ok(mut g) = prefs_arc.lock() {
                    g.anchor = next;
                    prefs::save_prefs(*g);
                }
                if is_child_alive(&mut child) {
                    stop_child(&mut child);
                    child = build_cmd(None, None, false).spawn().ok();
                }
            }
            TrayCmd::RefreshUi => {
                let _ = is_child_alive(&mut child);
            }
            TrayCmd::Quit => {
                stop_child(&mut child);
                break;
            }
        }
    }
    Ok(())
}
