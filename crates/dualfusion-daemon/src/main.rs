mod audio;
mod bt_pacer;
mod control;
mod devices;
mod ipc_server;
mod linux;
mod mock;
mod monitors;
mod opus_codec;
mod overclock;
mod pipewire_bridge;
mod traits;
mod worker;

use control::Control;
use dualfusion_core::ProfileStore;
use dualfusion_ipc::{ForegroundAppInfo, ForegroundSource};
use ipc_server::Socket;
use std::{
    env, io,
    path::PathBuf,
    sync::{Arc, atomic::Ordering},
    thread,
};
use tokio::signal::unix::{SignalKind, signal};
use traits::{ForegroundMonitor, NoAudio};
use worker::Bus;

struct MockForeground;
impl ForegroundMonitor for MockForeground {
    fn current(&self) -> Option<ForegroundAppInfo> {
        Some(ForegroundAppInfo {
            source: ForegroundSource::Niri,
            app_id: "dualfusion.mock".into(),
            title: "Mock Game".into(),
            pid: None,
        })
    }
}

fn main() -> io::Result<()> {
    let mut mock = false;
    let mut no_acl = false;
    let mut socket = None;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--mock") => mock = true,
            Some("--no-acl") => no_acl = true,
            Some("--socket") => {
                socket = Some(PathBuf::from(
                    args.next().ok_or(io::ErrorKind::InvalidInput)?,
                ))
            }
            Some("-h" | "--help") => {
                println!("dualfusiond [--mock] [--no-acl] [--socket PATH]");
                return Ok(());
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unknown argument; see --help",
                ));
            }
        }
    }
    let path = socket
        .or_else(|| {
            env::var_os("XDG_RUNTIME_DIR").map(|dir| PathBuf::from(dir).join("dualfusion.sock"))
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "set XDG_RUNTIME_DIR or --socket",
            )
        })?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    tokio::task::LocalSet::new().block_on(&runtime, run(path, mock, no_acl))
}

async fn run(path: PathBuf, mock: bool, no_acl: bool) -> io::Result<()> {
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    let socket = Socket::bind(path).await?;
    let directory = if mock {
        // Never edit physical profiles from a simulated controller. An explicit
        // XDG config root opts into persistence in a separate namespace.
        env::var_os("XDG_CONFIG_HOME").map(|p| PathBuf::from(p).join("dualfusion-mock"))
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|p| p.join("dualfusion"))
    };
    let store = match directory.as_ref().map(ProfileStore::load).transpose() {
        Ok(value) => value.unwrap_or_default(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => ProfileStore::default(),
        Err(e) => return Err(e),
    };
    let bus = Arc::new(Bus::default());
    let foreground: Box<dyn ForegroundMonitor> = if mock {
        Box::new(MockForeground)
    } else {
        Box::new(monitors::Monitors::start())
    };
    let control = Control::new(
        bus.clone(),
        mock,
        store,
        directory,
        if mock {
            Box::new(NoAudio)
        } else {
            Box::new(pipewire_bridge::NativeBridge::start(bus.audio.clone())?)
        },
        foreground,
    )?;
    let profile = control.worker_profile();
    let input = bus.clone();
    let worker = thread::Builder::new()
        .name("hid-input".into())
        .spawn(move || worker::run(input, profile, mock, no_acl))?;
    let monitor = async {
        while !worker.is_finished() {
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        }
        Err(io::Error::other("HID worker stopped"))
    };
    let result = tokio::select! {
        result=monitor=>result,
        result=socket.serve(control)=>result,
        _=interrupt.recv()=>Ok(()),
        _=terminate.recv()=>Ok(()),
    };
    bus.stop.store(true, Ordering::Release);
    worker
        .join()
        .map_err(|_| io::Error::other("HID worker panicked"))?;
    result
}
