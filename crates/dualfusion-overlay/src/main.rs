//! Non-interactive DualFusion overlay. Snapshot mode needs neither IPC nor a display.
#![forbid(unsafe_code)]

mod backend;
mod ipc_client;
mod renderer;

use dualfusion_ipc::OutputMode;
use std::{env, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HELP: &str = "dualfusion-overlay [--backend auto|gamescope|wayland] [--socket PATH]
dualfusion-overlay --snapshot FILE.png [--demo-sector xbox360|direct|virtual-ds5|keyboard|ds4]";

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let mut kind = backend::Kind::Auto;
    let mut png = None;
    let mut socket = None;
    let mut mode = OutputMode::Xbox360;
    while let Some(arg) = args.next() {
        if matches!(arg.as_str(), "--help" | "-h") {
            println!("{HELP}");
            return Ok(());
        }
        let value = args.next().ok_or(HELP)?;
        match arg.as_str() {
            "--snapshot" => png = Some(PathBuf::from(value)),
            "--socket" => socket = Some(PathBuf::from(value)),
            "--backend" => {
                kind = match value.as_str() {
                    "auto" => backend::Kind::Auto,
                    "wayland" => backend::Kind::Wayland,
                    "gamescope" => backend::Kind::Gamescope,
                    _ => return Err(HELP.into()),
                }
            }
            "--demo-sector" => {
                mode = match value.as_str() {
                    "direct" => OutputMode::Direct,
                    "xbox360" => OutputMode::Xbox360,
                    "virtual-ds5" | "virtual_ds5" => OutputMode::VirtualDs5,
                    "keyboard" => OutputMode::Keyboard,
                    "ds4" => OutputMode::Ds4,
                    _ => return Err(HELP.into()),
                }
            }
            _ => return Err(HELP.into()),
        }
    }
    if let Some(path) = png {
        let frame = renderer::Frame::demo(mode);
        renderer::render(&frame, renderer::Size::FULL)?.save_png(&path)?;
        println!("Saved {}", path.display());
        return Ok(());
    }
    let socket = socket
        .or_else(|| {
            env::var_os("XDG_RUNTIME_DIR").map(|path| PathBuf::from(path).join("dualfusion.sock"))
        })
        .ok_or("set XDG_RUNTIME_DIR or --socket")?;
    backend::run(kind, ipc_client::connect(socket)?)
}
