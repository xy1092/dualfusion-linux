mod anchor;
mod ipc;
mod tray;

use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
use tao::window::WindowBuilder;
use wry::WebViewBuilder;
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;
use wry::http::Response;

use anchor::FlyoutAnchor;

const EMBEDDED_HTML: &[u8] = include_bytes!(env!("DUALFUSION_DESKTOP_HTML_PATH"));

// Matches AkiR1n/DualFusion Win11 Fluent 2 compact flyout proportions (392 DIP).
const FLYOUT_W: f64 = 396.0;
const FLYOUT_H: f64 = 524.0;

#[derive(Debug)]
pub enum TrayCmd {
    ToggleWindow,
    ToggleAt(i32, i32),
    OpenPage(String),
    SetAnchor(FlyoutAnchor),
    RefreshUi,
    Quit,
}

#[derive(Debug)]
enum FlyoutEvent {
    HideWindow,
    DragWindow,
    SetPinned(bool),
    SetAnchor(FlyoutAnchor),
    SetReleaseOnHide(bool),
    RpcReply { req_id: u64, payload: String },
    QuitAll,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RpcCall {
    req_id: u64,
    method: String,
    #[serde(default)]
    args: Vec<Value>,
}

struct Cli {
    minimized: bool,
    no_tray: bool,
    flyout_child: bool,
    software_render: bool,
    anchor: Option<FlyoutAnchor>,
    tray_xy: Option<(i32, i32)>,
    initial_page: Option<String>,
    socket: PathBuf,
}

fn parse_cli() -> Cli {
    let mut minimized = false;
    let mut no_tray = false;
    let mut flyout_child = false;
    let mut software_render = false;
    let mut anchor = None;
    let mut tray_xy = None;
    let mut initial_page = None;
    let mut socket = ipc::default_socket_path();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--minimized" | "--tray" => minimized = true,
            "--no-tray" => no_tray = true,
            "--flyout-child" => flyout_child = true,
            "--software-render" => software_render = true,
            "--page" => {
                initial_page = args.next();
            }
            "--tray-xy" => {
                if let Some(val) = args.next()
                    && let Some((xs, ys)) = val.split_once(',')
                    && let (Ok(x), Ok(y)) = (xs.parse::<i32>(), ys.parse::<i32>())
                {
                    tray_xy = Some((x, y));
                }
            }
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
                    "Usage: dualfusion-desktop [--minimized] [--anchor POS] [--no-tray] [--software-render] [--socket PATH]\n  \
                     --minimized, --tray   Start minimized in the system tray (~6 MiB idle, zero WebKit)\n  \
                     --anchor POS          Flyout anchor: auto (default), bottom-right, top-right, bottom-left, top-left, bottom-center, top-center, center\n  \
                     --no-tray             Disable StatusNotifierItem system tray icon\n  \
                     --software-render     Disable WebKitGTK DMA-BUF GPU compositing (legacy Nvidia fallback)\n  \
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
        flyout_child,
        software_render,
        anchor,
        tray_xy,
        initial_page,
        socket,
    }
}

/// Pure-Rust tray supervisor process: NEVER initializes GTK, WebKitGTK, or GPU contexts.
/// Spawns `--flyout-child` on demand and reaps it completely when closed so idle RAM stays ~6 MiB!
fn run_tray_supervisor(cli: &Cli) -> Result<(), Box<dyn std::error::Error>> {
    let mut initial_prefs = anchor::load_prefs();
    if let Some(a) = cli.anchor {
        initial_prefs.anchor = a;
        anchor::save_prefs(initial_prefs);
    }
    let prefs = Arc::new(Mutex::new(initial_prefs));
    let (tx, rx) = mpsc::channel::<TrayCmd>();

    if !tray::spawn_tray(cli.socket.clone(), tx, prefs.clone()) {
        // Fallback: no SNI tray available in this desktop session, run standalone flyout directly.
        return run_flyout_window(cli);
    }

    let exe = std::env::current_exe()?;
    let mut child: Option<Child> = None;

    let spawn_child = |tray_xy: Option<(i32, i32)>, page: Option<&str>| -> Option<Child> {
        let mut cmd = Command::new(&exe);
        cmd.arg("--flyout-child").arg("--socket").arg(&cli.socket);
        if cli.software_render {
            cmd.arg("--software-render");
        }
        if let Some((x, y)) = tray_xy
            && (x > 0 || y > 0)
        {
            cmd.arg("--tray-xy").arg(format!("{x},{y}"));
        }
        if let Some(p) = page {
            cmd.arg("--page").arg(p);
        }
        cmd.spawn().ok()
    };

    let is_child_alive = |slot: &mut Option<Child>| -> bool {
        if let Some(c) = slot.as_mut() {
            match c.try_wait() {
                Ok(Some(status)) => {
                    *slot = None;
                    // Exit code 42 means user clicked the Power/Quit button inside the flyout.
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
        child = spawn_child(None, cli.initial_page.as_deref());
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
        // Keep prefs synced with any changes the user made inside the flyout's Settings page.
        let disk_prefs = anchor::load_prefs();
        if let Ok(mut g) = prefs.lock() {
            *g = disk_prefs;
        }
        match cmd {
            TrayCmd::ToggleAt(x, y) => {
                if is_child_alive(&mut child) {
                    stop_child(&mut child);
                } else {
                    child = spawn_child(Some((x, y)), None);
                }
            }
            TrayCmd::ToggleWindow => {
                if is_child_alive(&mut child) {
                    stop_child(&mut child);
                } else {
                    child = spawn_child(None, None);
                }
            }
            TrayCmd::OpenPage(page) => {
                stop_child(&mut child);
                child = spawn_child(None, Some(&page));
            }
            TrayCmd::SetAnchor(next) => {
                if let Ok(mut g) = prefs.lock() {
                    g.anchor = next;
                    anchor::save_prefs(*g);
                }
                if is_child_alive(&mut child) {
                    stop_child(&mut child);
                    child = spawn_child(None, None);
                }
            }
            TrayCmd::RefreshUi => {
                // Reap any child that exited with code 42 (Quit button inside flyout).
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

/// On-demand WebKitGTK flyout process. Exits completely on close so OS reclaims 100% of WebKit/GL RAM.
fn run_flyout_window(cli: &Cli) -> Result<(), Box<dyn std::error::Error>> {
    if cli.software_render && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        // SAFETY: called at startup before any threads or GTK/WebKit initialization.
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }

    let event_loop = EventLoopBuilder::<FlyoutEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut initial_prefs = anchor::load_prefs();
    if let Some(a) = cli.anchor {
        initial_prefs.anchor = a;
    }
    let prefs = Arc::new(Mutex::new(initial_prefs));
    let size = LogicalSize::new(FLYOUT_W, FLYOUT_H);

    let window = WindowBuilder::new()
        .with_title("DualFusion")
        .with_decorations(false)
        .with_inner_size(size)
        .with_min_inner_size(size)
        .with_max_inner_size(size)
        .with_resizable(false)
        .with_always_on_top(true)
        .with_visible(false)
        .build(&event_loop)?;

    let layer_active = anchor::init_window(&window, initial_prefs.anchor, FLYOUT_W, FLYOUT_H);
    if let Some((x, y)) = cli.tray_xy {
        anchor::apply_near_tray(&window, initial_prefs.anchor, x, y, FLYOUT_W, FLYOUT_H);
    }

    let ipc_socket: PathBuf = Path::new(&cli.socket).to_path_buf();
    let ipc_proxy = proxy.clone();
    let ipc_prefs = prefs.clone();
    let url = match cli.initial_page.as_deref() {
        Some(p) if !p.is_empty() && p != "home" => format!("dualfusion://localhost/?page={p}"),
        _ => "dualfusion://localhost/".to_string(),
    };

    let builder = WebViewBuilder::new()
        .with_custom_protocol("dualfusion".into(), move |_id, _req| {
            Response::builder()
                .header("Content-Type", "text/html; charset=utf-8")
                .body(EMBEDDED_HTML.to_vec().into())
                .unwrap()
        })
        .with_ipc_handler(move |req| {
            let body = req.body().to_string();
            let socket = ipc_socket.clone();
            let proxy = ipc_proxy.clone();
            let Ok(call) = serde_json::from_str::<RpcCall>(&body) else {
                return;
            };
            match call.method.as_str() {
                "window_hide" => {
                    let _ = proxy.send_event(FlyoutEvent::HideWindow);
                    let _ = proxy.send_event(FlyoutEvent::RpcReply {
                        req_id: call.req_id,
                        payload: r#"{"status":"ok"}"#.into(),
                    });
                    return;
                }
                "window_drag" => {
                    let _ = proxy.send_event(FlyoutEvent::DragWindow);
                    let _ = proxy.send_event(FlyoutEvent::RpcReply {
                        req_id: call.req_id,
                        payload: r#"{"status":"ok"}"#.into(),
                    });
                    return;
                }
                "window_set_pin" => {
                    let enable = call.args.first().and_then(Value::as_bool).unwrap_or(true);
                    let _ = proxy.send_event(FlyoutEvent::SetPinned(enable));
                    let _ = proxy.send_event(FlyoutEvent::RpcReply {
                        req_id: call.req_id,
                        payload: r#"{"status":"ok"}"#.into(),
                    });
                    return;
                }
                "window_get_prefs" | "window_get_anchor" => {
                    let p = ipc_prefs.lock().map(|g| *g).unwrap_or_default();
                    let payload = json!({
                        "status": "ok",
                        "data": {
                            "anchor": p.anchor.as_str(),
                            "release_on_hide": p.release_on_hide,
                        }
                    })
                    .to_string();
                    let _ = proxy.send_event(FlyoutEvent::RpcReply {
                        req_id: call.req_id,
                        payload,
                    });
                    return;
                }
                "window_set_anchor" => {
                    let raw = call.args.first().and_then(Value::as_str).unwrap_or("auto");
                    if let Some(next) = FlyoutAnchor::parse(raw) {
                        let _ = proxy.send_event(FlyoutEvent::SetAnchor(next));
                    }
                    let _ = proxy.send_event(FlyoutEvent::RpcReply {
                        req_id: call.req_id,
                        payload: r#"{"status":"ok"}"#.into(),
                    });
                    return;
                }
                "window_set_release_on_hide" => {
                    let enable = call.args.first().and_then(Value::as_bool).unwrap_or(true);
                    let _ = proxy.send_event(FlyoutEvent::SetReleaseOnHide(enable));
                    let _ = proxy.send_event(FlyoutEvent::RpcReply {
                        req_id: call.req_id,
                        payload: r#"{"status":"ok"}"#.into(),
                    });
                    return;
                }
                "window_quit" => {
                    let _ = proxy.send_event(FlyoutEvent::QuitAll);
                    let _ = proxy.send_event(FlyoutEvent::RpcReply {
                        req_id: call.req_id,
                        payload: r#"{"status":"ok"}"#.into(),
                    });
                    return;
                }
                _ => {}
            }
            thread::spawn(move || {
                let reply = ipc::dispatch(&socket, &call.method, &call.args);
                let payload = serde_json::to_string(&reply).unwrap_or_else(|_| {
                    r#"{"status":"error","code":"encode","message":"encode error"}"#.into()
                });
                let _ = proxy.send_event(FlyoutEvent::RpcReply {
                    req_id: call.req_id,
                    payload,
                });
            });
        })
        .with_url(&url);

    #[cfg(target_os = "linux")]
    let webview = {
        let vbox = window
            .default_vbox()
            .ok_or("tao GTK window missing default_vbox")?;
        builder.build_gtk(vbox)?
    };
    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window)?;

    window.set_visible(true);
    window.set_focus();

    let is_child = cli.flyout_child;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            }
            | Event::UserEvent(FlyoutEvent::HideWindow) => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(FlyoutEvent::DragWindow) => {
                if !layer_active {
                    let _ = window.drag_window();
                }
            }
            Event::UserEvent(FlyoutEvent::SetPinned(enable)) => {
                if !layer_active {
                    window.set_always_on_top(enable);
                }
            }
            Event::UserEvent(FlyoutEvent::SetAnchor(next)) => {
                if let Ok(mut g) = prefs.lock() {
                    g.anchor = next;
                    anchor::save_prefs(*g);
                }
                anchor::apply_anchor(&window, next, FLYOUT_W, FLYOUT_H);
            }
            Event::UserEvent(FlyoutEvent::SetReleaseOnHide(enable)) => {
                if let Ok(mut g) = prefs.lock() {
                    g.release_on_hide = enable;
                    anchor::save_prefs(*g);
                }
            }
            Event::UserEvent(FlyoutEvent::RpcReply { req_id, payload }) => {
                let script =
                    format!("window.__DF_REPLY__ && window.__DF_REPLY__({req_id}, {payload})");
                let _ = webview.evaluate_script(&script);
            }
            Event::UserEvent(FlyoutEvent::QuitAll) => {
                if is_child {
                    // Signal tray supervisor to terminate the whole app cleanly.
                    std::process::exit(42);
                }
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = parse_cli();
    if cli.flyout_child || cli.no_tray {
        run_flyout_window(&cli)
    } else {
        run_tray_supervisor(&cli)
    }
}
