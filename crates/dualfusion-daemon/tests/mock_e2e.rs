//! Real binaries, real Unix sockets, no device nodes, privileges or user profiles.
use dualfusion_ipc::{IpcEvent, IpcResponse, MAX_LINE_BYTES, decode_line, encode_line};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::OnceLock,
    thread,
    time::{Duration, Instant},
};

const DAEMON: &str = env!("CARGO_BIN_EXE_dualfusiond");

// Cargo only sets CARGO_BIN_EXE_* for binaries in this package. Ask Cargo
// for the sibling CLI artifact, including when running just this test on a
// fresh target. No network or lockfile updates are permitted.
fn cli() -> &'static Path {
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(|| {
        let output = Command::new(env!("CARGO"))
            .args([
                "build",
                "--offline",
                "--locked",
                "--message-format=json",
                "-p",
                "dualfusion-cli",
                "--bin",
                "dualfusionctl",
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find_map(|v| v["executable"].as_str().map(PathBuf::from))
            .unwrap()
    })
}

struct Server {
    child: Child,
    socket: PathBuf,
    dir: PathBuf,
}
impl Server {
    fn start(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("df-{}-{tag}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let socket = dir.join("mock.sock");
        // Exercise stale socket handling at every startup.
        drop(UnixListener::bind(&socket).unwrap());
        let child = Command::new(DAEMON)
            .args(["--mock", "--socket"])
            .arg(&socket)
            .env_remove("XDG_CONFIG_HOME")
            .stdin(Stdio::null())
            .spawn()
            .unwrap();
        let mut server = Self { child, socket, dir };
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if UnixStream::connect(&server.socket).is_ok() {
                break;
            }
            assert!(server.child.try_wait().unwrap().is_none());
            assert!(Instant::now() < deadline, "mock did not start");
            thread::sleep(Duration::from_millis(5));
        }
        server
    }
    fn connect(&self) -> BufReader<UnixStream> {
        let conn = UnixStream::connect(&self.socket).unwrap();
        conn.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        conn.set_write_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        BufReader::new(conn)
    }
    fn ctl(&self, args: &[&str]) -> Value {
        let result = Command::new(cli())
            .arg("--socket")
            .arg(&self.socket)
            .args(args)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        let reply: Value = decode_line(&result.stdout).unwrap();
        assert!(
            reply["status"] == "ok" || reply["status"] == "state",
            "{reply}"
        );
        reply
    }
    fn until(&self, predicate: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let state = self.ctl(&["status"])["data"].take();
            if predicate(&state) {
                return state;
            }
            assert!(Instant::now() < deadline, "last state {state}");
            thread::sleep(Duration::from_millis(10));
        }
    }
    fn stop(&mut self, signal: i32) {
        // SAFETY: signal only our still-owned test child.
        assert_eq!(unsafe { libc::kill(self.child.id() as i32, signal) }, 0);
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            assert!(Instant::now() < deadline, "daemon did not exit");
            thread::sleep(Duration::from_millis(5));
        }
        assert!(!self.socket.exists());
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        let _ = fs::remove_file(&self.socket);
        let _ = fs::remove_dir(&self.dir);
    }
}

fn send(reader: &mut BufReader<UnixStream>, value: Value) {
    reader
        .get_mut()
        .write_all(&encode_line(&value).unwrap())
        .unwrap();
}
fn receive(reader: &mut BufReader<UnixStream>) -> Value {
    let mut line = String::new();
    assert!(reader.read_line(&mut line).unwrap() > 0);
    decode_line(line).unwrap()
}
fn wait_event(
    reader: &mut BufReader<UnixStream>,
    topic: &str,
    predicate: impl Fn(&Value) -> bool,
) -> Value {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let event = receive(reader);
        assert!(
            serde_json::from_value::<IpcEvent>(event.clone()).is_ok(),
            "{event}"
        );
        if event["topic"] == topic && predicate(&event["data"]) {
            return event;
        }
        assert!(Instant::now() < deadline, "missing {topic}; last {event}");
    }
}

#[test]
fn real_cli_and_mock_stream_mode_switch_and_mute_hold() {
    let mut server = Server::start("cli");
    let initial = server.until(|s| s["model"] == "dualsense" && s["polling"]["hz"] == 1000);
    assert_eq!(initial["transport"], "usb");
    assert_eq!(server.ctl(&["poll-info"])["data"]["measured"]["hz"], 1000);
    assert_eq!(server.ctl(&["bt-debug"])["data"]["opus_version"], "mock");
    server.ctl(&["audio-route", "headset"]);
    server.ctl(&["mute-target", "default"]);
    assert_eq!(
        server.ctl(&["status"])["data"]["mute_target"],
        "default_system_mic"
    );
    server.ctl(&["mute-target", "test-source"]);
    assert_eq!(
        server.ctl(&["status"])["data"]["mute_target"]["named_target"],
        "test-source"
    );
    server.ctl(&["mute-target", "controller"]);
    assert_eq!(initial["effective_mode"], "direct");
    let mut watch = server.connect();
    send(
        &mut watch,
        json!({"id":1,"op":"subscribe","topics":["state","radial","telemetry","bt_debug"],"telemetry_hz":60}),
    );
    assert_eq!(receive(&mut watch), json!({"id":1,"status":"ok"}));
    wait_event(&mut watch, "state", |d| d["model"] == "dualsense");
    wait_event(&mut watch, "telemetry", |d| d["rx"] == 128);
    for mode in ["direct", "xbox360", "ds4", "keyboard", "virtual-ds5"] {
        server.ctl(&["mode", mode]);
        assert_eq!(
            server.ctl(&["status"])["data"]["effective_mode"],
            mode.replace('-', "_")
        );
    }
    for cmd in [
        &["pause"][..],
        &["hide", "on"],
        &["rumble", "67"],
        &["mute", "on"],
        &["speaker", "50"],
        &[
            "a2h",
            "on",
            "--gain",
            "1.5",
            "--highpass-hz",
            "30",
            "--lowpass-hz",
            "160",
            "--stereo-separation",
            "0.75",
            "--threshold",
            "0.1",
        ],
    ] {
        server.ctl(cmd);
    }
    let status = server.ctl(&["status"]);
    assert!(matches!(
        serde_json::from_value::<IpcResponse>(status.clone()).unwrap(),
        IpcResponse::State { .. }
    ));
    let s = &status["data"];
    assert_eq!(s["paused"], true);
    assert_eq!(s["hide_physical"], true);
    assert_eq!(s["rumble_percent"], 67);
    assert_eq!(s["speaker_volume"], 50);
    assert_eq!(s["audio_to_haptics"]["enabled"], true);
    assert_eq!(s["audio_to_haptics"]["gain"], 1.5);
    assert_eq!(s["audio_to_haptics"]["highpass_hz"], 30);
    assert_eq!(s["audio_to_haptics"]["lowpass_hz"], 160);
    assert_eq!(s["audio_to_haptics"]["stereo_separation"], 0.75);
    server.ctl(&["resume"]);
    server.ctl(&["hide", "off"]);
    server.ctl(&["mock", "button", "mute", "down"]);
    wait_event(&mut watch, "radial", |d| d["open"] == true);
    server.ctl(&["mock", "button", "mute", "up"]);
    // Give the core its continuous 60 ms neutral gate in simulated time.
    for _ in 0..6 {
        wait_event(&mut watch, "telemetry", |d| d["buttons"] == 0);
    }
    server.ctl(&["mock", "stick", "right", "128", "0"]);
    wait_event(&mut watch, "radial", |d| {
        d["highlighted_sector"] == "xbox360"
    });
    server.ctl(&["mock", "stick", "right", "128", "128"]);
    wait_event(&mut watch, "radial", |d| d["open"] == false);
    let s = server.until(|s| s["effective_mode"] == "xbox360");
    assert_eq!(s["muted"], true, "holding mute must not toggle");
    assert_eq!(s["paused"], false);
    assert_eq!(s["hide_physical"], false);
    server.ctl(&["mock", "transport", "bluetooth"]);
    server.until(|s| {
        s["transport"] == "bluetooth"
            && s["polling"]["hz"] == 250
            && s["effective_mode"] == "virtual_ds5"
    });
    server.ctl(&["mock", "bt", "0x36"]);
    wait_event(&mut watch, "bt_debug", |d| d["packets_36"] == 1);
    for kind in ["trigger", "haptics-left", "haptics-right", "haptics-both"] {
        server.ctl(&["test", kind]);
    }
    wait_event(&mut watch, "bt_debug", |d| d["haptic_peak_pct"] == 80);
    server.ctl(&["test", "speaker"]);
    wait_event(&mut watch, "bt_debug", |d| d["audio_peak_pct"] == 80);
    server.ctl(&["mock", "radial", "open"]);
    wait_event(&mut watch, "radial", |d| d["open"] == true);
    server.ctl(&["mock", "radial", "close"]);
    server.ctl(&["profile", "save-fg", "Game Name"]);
    assert_eq!(
        server.ctl(&["profile", "list"])["profiles"][1]["name"],
        "Game Name"
    );
    server.stop(libc::SIGTERM);
}

#[test]
fn independent_clients_throttling_oversize_and_profile_operations() {
    let mut server = Server::start("ipc");
    assert_eq!(
        fs::metadata(&server.socket).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let mut control = server.connect();
    let mut telemetry = server.connect();
    send(
        &mut telemetry,
        json!({"id":2,"op":"subscribe","topics":["telemetry"],"telemetry_hz":5}),
    );
    assert_eq!(receive(&mut telemetry)["status"], "ok");
    assert_eq!(receive(&mut telemetry)["topic"], "telemetry");
    let start = Instant::now();
    assert_eq!(receive(&mut telemetry)["topic"], "telemetry");
    assert!(start.elapsed() >= Duration::from_millis(120));

    send(
        &mut control,
        json!({"id":3,"op":"set_rumble","percent":101}),
    );
    assert_eq!(receive(&mut control)["status"], "error");
    send(
        &mut control,
        json!({"id":4,"op":"profile_upsert","profile":{"id":"global","is_global":true,
        "name":"Test","steam_app_ids":[],"niri_app_ids":[],"process_names":[],"foreground_only":false,
        "wired_mode":"ds4","bt_mode":"direct","rumble_percent":92,"speaker_volume":-1,"sync":true,
        "left":{"mode":"off"},"right":{"mode":"off"},"audio_to_haptics":{"enabled":false,"gain":1.0,"threshold":0.0,"lowpass_hz":180}}}),
    );
    assert_eq!(receive(&mut control)["status"], "ok");
    send(
        &mut control,
        json!({"id":5,"op":"set_triggers","scope":"global","sync":true,
        "left":{"mode":"feedback","position":2,"strength":4},"right":{"mode":"off"}}),
    );
    assert_eq!(receive(&mut control)["status"], "ok");
    wait_event(&mut telemetry, "telemetry", |d| {
        d["right_trigger"]["strength"] == 4
    });
    let mut logs = server.connect();
    send(
        &mut logs,
        json!({"id":6,"op":"subscribe","topics":["ops_log"],"telemetry_hz":30}),
    );
    assert_eq!(receive(&mut logs)["status"], "ok");
    wait_event(&mut logs, "ops_log", |d| {
        d["mapped_output"].as_str().unwrap().contains("Ds4")
    });
    // The logs client deliberately stops reading.
    let mut oversized = server.connect();
    let _ = oversized
        .get_mut()
        .write_all(&vec![b' '; MAX_LINE_BYTES + 1]);
    match oversized.read(&mut [0u8; 1]) {
        Ok(0) => {}
        Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => {}
        other => panic!("oversize socket not closed: {other:?}"),
    }
    send(&mut control, json!({"id":7,"op":"get_state"}));
    assert_eq!(receive(&mut control)["data"]["rumble_percent"], 92);
    server.stop(libc::SIGINT);
}

#[test]
fn pipelined_requests_drain_after_half_close() {
    let mut server = Server::start("half");
    let mut reader = server.connect();
    reader.get_mut().write_all(b"not-json\n").unwrap();
    send(&mut reader, json!({"id":8,"op":"get_state","version":"v2"}));
    send(&mut reader, json!({"id":9,"op":"get_state"}));
    reader
        .get_mut()
        .shutdown(std::net::Shutdown::Write)
        .unwrap();
    assert_eq!(receive(&mut reader)["status"], "error");
    let bad = receive(&mut reader);
    assert_eq!(bad["id"], 8);
    assert_eq!(bad["status"], "error");
    let last = receive(&mut reader);
    assert_eq!(last["id"], 9);
    assert_eq!(last["status"], "state");
    assert_eq!(reader.read(&mut [0; 1]).unwrap(), 0);
    server.stop(libc::SIGTERM);
}

#[test]
fn live_socket_and_regular_files_are_never_unlinked() {
    let mut server = Server::start("paths");
    let start = || {
        Command::new(DAEMON)
            .args(["--mock", "--socket"])
            .arg(&server.socket)
            .output()
            .unwrap()
    };
    assert!(!start().status.success());
    assert!(UnixStream::connect(&server.socket).is_ok());
    let file = server.dir.join("regular");
    fs::write(&file, "keep").unwrap();
    let output = Command::new(DAEMON)
        .args(["--mock", "--socket"])
        .arg(&file)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(fs::read_to_string(&file).unwrap(), "keep");
    fs::remove_file(file).unwrap();
    server.stop(libc::SIGTERM);
}
