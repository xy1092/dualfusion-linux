mod ipc;
mod tray;

use std::path::PathBuf;
use std::thread;

use serde::Deserialize;
use serde_json::Value;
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

const EMBEDDED_HTML: &[u8] = include_bytes!(env!("DUALFUSION_DESKTOP_HTML_PATH"));

#[derive(Debug)]
pub enum UserEvent {
    ToggleWindow,
    RefreshUi,
    RpcReply { req_id: u64, payload: String },
    Quit,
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
    socket: PathBuf,
}

fn parse_cli() -> Cli {
    let mut minimized = false;
    let mut no_tray = false;
    let mut socket = ipc::default_socket_path();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--minimized" | "--tray" => minimized = true,
            "--no-tray" => no_tray = true,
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
                    "Usage: dualfusion-desktop [--minimized] [--no-tray] [--socket PATH]\n  \
                     --minimized, --tray   Start minimized in the system tray\n  \
                     --no-tray             Disable StatusNotifierItem system tray icon\n  \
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
        socket,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = parse_cli();

    // Prevent blank WebKitGTK DMA-BUF surfaces on Wayland + Nvidia unless user explicitly configured it.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
        && std::env::var_os("WAYLAND_DISPLAY").is_some()
        && std::path::Path::new("/proc/driver/nvidia/version").exists()
    {
        // SAFETY: called at startup before any threads or GTK/WebKit initialization.
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let tray_active = if cli.no_tray {
        false
    } else {
        tray::spawn_tray(cli.socket.clone(), proxy.clone())
    };
    let mut visible = !cli.minimized || !tray_active;

    let window = WindowBuilder::new()
        .with_title("DualFusion")
        .with_inner_size(LogicalSize::new(1080.0, 720.0))
        .with_min_inner_size(LogicalSize::new(760.0, 520.0))
        .with_visible(visible)
        .build(&event_loop)?;

    let ipc_socket = cli.socket.clone();
    let ipc_proxy = proxy.clone();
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
            thread::spawn(move || {
                let Ok(call) = serde_json::from_str::<RpcCall>(&body) else {
                    return;
                };
                let reply = ipc::dispatch(&socket, &call.method, &call.args);
                let payload = serde_json::to_string(&reply).unwrap_or_else(|_| {
                    r#"{"status":"error","code":"encode","message":"encode error"}"#.into()
                });
                let _ = proxy.send_event(UserEvent::RpcReply {
                    req_id: call.req_id,
                    payload,
                });
            });
        })
        .with_url("dualfusion://localhost/");

    #[cfg(target_os = "linux")]
    let webview = {
        let vbox = window
            .default_vbox()
            .ok_or("tao GTK window missing default_vbox")?;
        builder.build_gtk(vbox)?
    };
    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if tray_active {
                    visible = false;
                    window.set_visible(false);
                } else {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(UserEvent::ToggleWindow) => {
                visible = !visible;
                window.set_visible(visible);
                if visible {
                    window.set_focus();
                }
            }
            Event::UserEvent(UserEvent::RefreshUi) => {
                let _ = webview.evaluate_script("window.__DF_REFRESH__ && window.__DF_REFRESH__()");
            }
            Event::UserEvent(UserEvent::RpcReply { req_id, payload }) => {
                let script =
                    format!("window.__DF_REPLY__ && window.__DF_REPLY__({req_id}, {payload})");
                let _ = webview.evaluate_script(&script);
            }
            Event::UserEvent(UserEvent::Quit) => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
