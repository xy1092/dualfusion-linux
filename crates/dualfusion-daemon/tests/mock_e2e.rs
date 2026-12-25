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
        let child = Self::spawn(&dir, &socket);
        Self { child, socket, dir }
    }
    fn spawn(dir: &Path, socket: &Path) -> Child {
        // Exercise stale socket handling at every startup.
        drop(UnixListener::bind(socket).unwrap());
        let mut child = Command::new(DAEMON)
            .args(["--mock", "--socket"])
            .arg(socket)
            .env("XDG_CONFIG_HOME", dir)
            .stdin(Stdio::null())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if UnixStream::connect(socket).is_ok() {
                break;
            }
            assert!(child.try_wait().unwrap().is_none());
            assert!(Instant::now() < deadline, "mock did not start");
            thread::sleep(Duration::from_millis(5));
        }
        child
    }
    fn request(&self, mut request: Value) -> Value {
        let mut stream = self.connect();
        request["id"] = json!(42);
        send(&mut stream, request);
        let response = receive(&mut stream);
        assert_eq!(response["id"], 42);
        response
    }
    fn data(&self, request: Value) -> Value {
        let mut response = self.request(request);
        assert_eq!(response["status"], "ok", "{response}");
        response["data"].take()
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
        let _ = fs::remove_dir_all(self.dir.join("dualfusion-mock"));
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
    let recent = server.data(json!({"op":"get_ops_log","limit":1}));
    assert!(recent[0]["mapped_output"].as_str().unwrap().contains("Ds4"));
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
fn full_settings_profile_editing_and_diagnostics_survive_restart() {
    let mut server = Server::start("settings");
    let defaults = server.ctl(&["settings", "show"])["data"].take();
    assert_eq!(defaults["language"], "zh_cn");
    assert_eq!(defaults["auto_switch"], true);
    assert_eq!(defaults["hud_anchor"], "bottom_center");
    let saved = server.data(json!({"op":"set_app_settings","patch":{
        "auto_switch":false, "language":"en", "accent_preset":"orchid",
        "radial_trigger":"TouchOptions", "radial_anchor":"top_left",
        "slider_target":"speaker_vol", "bt_audio_headset":true, "allow_bt_mic":false
    }}));
    assert_eq!(saved["hud_anchor"], defaults["hud_anchor"]);
    assert_eq!(saved["auto_switch"], false);
    for patch in [
        json!(null),
        json!({"language":"bad"}),
        json!({"typo":false}),
    ] {
        assert_eq!(
            server.request(json!({"op":"set_app_settings","patch":patch}))["status"],
            "error"
        );
    }
    let mut watch = server.connect();
    send(
        &mut watch,
        json!({"id":2,"op":"subscribe","topics":["radial"],"telemetry_hz":60}),
    );
    assert_eq!(receive(&mut watch)["status"], "ok");
    for key in ["touch", "options"] {
        server.ctl(&["mock", "button", key, "down"]);
    }
    wait_event(&mut watch, "radial", |d| {
        d["open"] == true && d["anchor"] == "top_left" && d["slider_target"] == "speaker_vol"
    });
    let saved = server.data(json!({"op":"set_app_settings","patch":{
        "radial_anchor":"bottom_right", "slider_target":"rumble"
    }}));
    wait_event(&mut watch, "radial", |d| {
        d["open"] == true
            && d["anchor"] == "bottom_right"
            && d["slider_target"] == "rumble"
            && d["slider_value"] == 100.0
    });
    drop(watch);

    server.ctl(&["profile", "save-fg", "private-game-name"]);
    let list = server.ctl(&["profile", "list"]);
    assert_eq!(list["profiles"], list["data"]);
    let item = &list["data"][1];
    let id = item["id"].as_str().unwrap();
    assert_eq!(item["is_global"], false);
    assert_eq!(item["niri_app_ids"], json!(["dualfusion.mock"]));
    let original = server.ctl(&["profile", "show", id])["data"].take();
    let mut bindings = original["button_map"]["bindings"].clone();
    bindings[0]["base"] = json!(8);
    let updated = server.data(json!({"op":"profile_patch","profile_id":id,"patch":{
        "wired_mode":"ds4", "left_stick":{"deadzone":0.25,"curve":{"Custom":1.5}},
        "right_stick":{"invert_y":true}, "l2_trigger":{"rapid_trigger":15},
        "r2_trigger":{"hair_trigger":40}, "gyro":{"mode":"Mouse","bias":[1,2,3]},
        "touchpad":{"sensitivity_percent":150,"tap_to_click":false},
        "lightbar_mode":{"CustomRgb":[3,4,5]}, "button_map":{"bindings":bindings},
        "keyboard_preset":{"left":"Arrows"}, "audio_to_haptics":{"gain":2.5},
        "adaptive_triggers":{"left":{"Feedback":{"start_pos":1,"force":5}}}
    }}));
    assert_eq!(updated["left_stick"]["curve"]["Custom"], 1.5);
    assert_eq!(updated["left_stick"]["deadzone"], 0.25);
    assert_eq!(updated["right_stick"]["invert_y"], true);
    assert_eq!(updated["l2_trigger"]["rapid_trigger"], 15);
    assert_eq!(updated["r2_trigger"]["hair_trigger"], 40);
    assert_eq!(updated["gyro"]["mode"], "Mouse");
    assert_eq!(updated["touchpad"]["sensitivity_percent"], 150);
    assert_eq!(updated["lightbar_mode"]["CustomRgb"], json!([3, 4, 5]));
    assert_eq!(updated["button_map"]["bindings"], bindings);
    assert_eq!(updated["keyboard_preset"]["left"], "Arrows");
    assert_eq!(
        updated["keyboard_preset"]["right"],
        original["keyboard_preset"]["right"]
    );
    assert_eq!(updated["audio_to_haptics"]["gain"], 2.5);
    assert_eq!(server.ctl(&["profile", "show"])["data"]["is_global"], true);
    for patch in [
        json!({"is_global":true}),
        json!({"id":"new"}),
        json!({"left_stick":{"deadzone":0.9}}),
        json!({"rumble_percent":101}),
        json!({"touchpad":{"mode":"unknown"}}),
        json!([]),
        json!({"audio_to_haptics":{"gain":-2.0}}),
    ] {
        assert_eq!(
            server.request(json!({"op":"profile_patch","profile_id":id,"patch":patch}))["status"],
            "error"
        );
    }
    server.stop(libc::SIGTERM);
    server.child = Server::spawn(&server.dir, &server.socket);
    assert_eq!(server.ctl(&["settings", "show"])["data"], saved);
    assert_eq!(server.ctl(&["profile", "select", id])["data"], updated);
    server.until(|s| {
        s["active_profile_id"] == id && s["effective_mode"] == "ds4" && s["model"] == "dualsense"
    });
    let changed = server.data(json!({"op":"profile_patch","patch":{
        "left_stick":{"curve":"Precision"}, "lightbar_mode":"Emerald",
        "adaptive_triggers":{"left":{"Weapon":{"start_pos":1,"end_pos":5,"force":3}}}
    }}));
    assert_eq!(changed["left_stick"]["curve"], "Precision");
    assert_eq!(changed["left_stick"]["deadzone"], 0.25);
    assert_eq!(changed["lightbar_mode"], "Emerald");
    assert_eq!(changed["adaptive_triggers"]["left"]["Weapon"]["force"], 3);
    assert_eq!(
        server.data(json!({"op":"calibrate_gyro"}))["bias"],
        json!([0.0, 0.0, 0.0])
    );
    assert_eq!(
        server.data(json!({"op":"calibrate_gyro","reset":true}))["bias"],
        json!([0.0, 0.0, 0.0])
    );
    let desktop = server.ctl(&["profile", "desktop-preset"])["data"].take();
    assert_eq!(desktop["keyboard_preset"]["left"], "Wasd");
    assert_eq!(desktop["touchpad"]["mode"], "Mouse");
    assert_eq!(desktop["touchpad"]["tap_to_click"], true);
    assert_eq!(desktop["touchpad"]["two_finger_scroll"], true);
    let cleared = server.data(json!({"op":"profile_clear_keyboard_preset"}));
    assert_eq!(cleared["keyboard_preset"]["left"], "Off");
    assert_eq!(server.ctl(&["profile", "reset", id])["data"], original);
    let health = server.ctl(&["health"])["data"].take();
    assert_eq!(health["pipewire_online"], true);
    assert_eq!(health["version"], env!("CARGO_PKG_VERSION"));
    assert!(health["hidraw_count"].is_u64());
    for field in [
        "uhid_accessible",
        "uinput_accessible",
        "acl_helper_present",
        "usb_sink_ready",
        "jspoll_ready",
    ] {
        assert!(health[field].is_boolean(), "{field}");
    }
    let report = server.ctl(&["diag-report"])["data"]["report"]
        .as_str()
        .unwrap()
        .to_owned();
    for label in [
        "kernel",
        "OS",
        "system_health",
        "poll_info",
        "bt_debug",
        "app_settings",
        "active_profile",
        "health_warnings",
        "ops_log",
    ] {
        assert!(report.contains(label), "{report}");
    }
    assert!(!report.contains("private-game-name") && !report.contains(id));
    assert!(!report.contains(server.dir.to_str().unwrap()));
    assert_eq!(
        server.request(json!({"op":"profile_delete","profile_id":"global"}))["status"],
        "error"
    );
    server.ctl(&["profile", "delete", id]);
    assert_eq!(
        server.ctl(&["status"])["data"]["active_profile_id"],
        "global"
    );
    assert_eq!(
        server.request(json!({"op":"profile_get","profile_id":id}))["status"],
        "error"
    );
    assert_eq!(server.ctl(&["settings", "reset"])["data"], defaults);
    server.ctl(&["pause"]);
    let log = server.data(json!({"op":"get_ops_log","limit":1}));
    assert_eq!(log.as_array().unwrap().len(), 1);
    assert_eq!(log[0]["mapped_output"], "pause");
    server.ctl(&["ops-log", "--clear"]);
    assert_eq!(server.ctl(&["ops-log"])["data"], json!([]));
    server.stop(libc::SIGTERM);
    server.child = Server::spawn(&server.dir, &server.socket);
    assert_eq!(server.ctl(&["settings", "show"])["data"], defaults);
    assert_eq!(
        server.ctl(&["profile", "list"])["data"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    server.stop(libc::SIGTERM);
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

#[test]
fn mock_usb_polling_cli_and_trigger_policy_roundtrip() {
    let server = Server::start("poll-toggle");
    for (command, expected) in [("status", 0), ("on", 1), ("status", 1), ("off", 0)] {
        let reply = server.ctl(&["overclock", command]);
        let info = &reply["data"];
        assert_eq!(info["active_module_jspoll"], expected);
        assert_eq!(info["oc_module_loaded"], false);
        assert_eq!(info["can_toggle"], true);
        assert_eq!(info["pending"], false);
        assert_eq!(info["simulated"], true);
        assert!(info["requested_boot_jspoll"].is_null());
        assert!(info.get("measured_hz").is_some());
    }
    assert_eq!(
        server.request(json!({"op":"set_usb_polling","enabled":"1"}))["status"],
        "error"
    );
    let bow = json!({"Bow":{"start_zone":2,"end_zone":6,"force":5,"snap":4}});
    let profile = server.data(
        json!({"op":"profile_patch","patch":{"override_native_triggers":true,
        "adaptive_triggers":{"left":bow}}}),
    );
    assert_eq!(profile["override_native_triggers"], true);
    assert_eq!(profile["adaptive_triggers"]["left"], bow);
    assert_eq!(
        server.request(json!({"op":"set_triggers","scope":"global","sync":true,
        "left":{"mode":"off"},"right":{"mode":"off"}}))["status"],
        "ok"
    );
    assert!(server.ctl(&["status"])["data"]["global_triggers"].is_object());
    server.data(json!({"op":"clear_global_triggers"}));
    assert!(server.ctl(&["status"])["data"]["global_triggers"].is_null());
}

#[test]
fn live_parameters_persist_and_cli_roundtrips_full_profile() {
    let mut server = Server::start("live-import");
    assert_eq!(server.ctl(&["status"])["data"]["edge_persona"], false);
    server.ctl(&["edge-persona", "on"]);
    let state = server.ctl(&["status"]);
    assert_eq!(state["data"]["edge_persona"], true);
    assert_eq!(state["data"]["isolation_degraded"], false);
    server.ctl(&["mode", "virtual-ds5"]);
    server.ctl(&["rumble", "41"]);
    server.ctl(&["speaker", "32"]);
    server.ctl(&["a2h", "on", "--gain", "1.75"]);
    assert_eq!(
        server.request(json!({"op":"set_triggers","scope":"profile","sync":true,
        "left":{"mode":"feedback","position":3,"strength":5},"right":{"mode":"off"}}))["status"],
        "ok"
    );
    server.stop(libc::SIGTERM);
    server.child = Server::spawn(&server.dir, &server.socket);
    let exported = Command::new(cli())
        .arg("--socket")
        .arg(&server.socket)
        .args(["profile", "export", "global"])
        .output()
        .unwrap();
    assert!(exported.status.success());
    let mut p: Value = serde_json::from_slice(&exported.stdout).unwrap();
    assert_eq!(p["wired_mode"], "virtual_ds5");
    assert_eq!(p["edge_persona"], true);
    assert_eq!(p["rumble_percent"], 41);
    assert_eq!(p["speaker_volume"], 32);
    assert_eq!(p["audio_to_haptics"]["gain"], 1.75);
    assert_eq!(p["adaptive_triggers"]["left"]["Feedback"]["force"], 5);
    p["id"] = json!("desktop");
    p["name"] = json!("Custom desktop");
    p["is_global"] = json!(false);
    p["niri_app_ids"] = json!(["desktop", "other"]);
    p["button_map"]["bindings"][5]["hybrid_key"] = json!({"Key":{"key":30,"modifiers":5}});
    p["chords"] = json!([{"key_a":1,"key_b":2,"target_button":32,"target_key":null}]);
    let path = server.dir.join("dualfusion-mock/import.json");
    fs::write(&path, p.to_string()).unwrap();
    let restored = server.ctl(&["profile", "import", path.to_str().unwrap()]);
    // Compare typed f32 fields, not their f64 JSON Value expansions.
    let profile = |v: Value| serde_json::from_value::<dualfusion_core::Profile>(v).unwrap();
    assert_eq!(profile(restored["data"].clone()), profile(p.clone()));
    let json = server.data(json!({"op":"profile_export","profile_id":"global"}))["json"].take();
    let merged =
        server.data(json!({"op":"profile_import","target_profile_id":"desktop","json":json}));
    assert_eq!(merged["id"], "desktop");
    assert_eq!(merged["name"], p["name"]);
    assert_eq!(merged["niri_app_ids"], p["niri_app_ids"]);
    assert_eq!(merged["chords"], json!([]));
    for (field, value) in [("lowpass_hz", json!(301)), ("threshold", json!(1.1))] {
        let mut invalid = p.clone();
        invalid["audio_to_haptics"][field] = value;
        assert_eq!(
            server.request(json!({"op":"profile_import","json":invalid.to_string()}))["status"],
            "error"
        );
    }
    p["button_map"]["bindings"][5]["hybrid_key"]["Key"]["key"] = json!(900);
    assert_eq!(
        server.request(json!({"op":"profile_patch","profile_id":"desktop",
        "patch":{"button_map":p["button_map"]}}))["status"],
        "error"
    );
    assert_eq!(server.ctl(&["profile", "show", "desktop"])["data"], merged);
}

#[test]
fn quick_remap_is_repeatable_and_live_controls_keep_wheel_open() {
    let server = Server::start("quick-live");
    let mut events = server.connect();
    send(
        &mut events,
        json!({"id":1,"op":"subscribe","topics":["state","radial"],"telemetry_hz":30}),
    );
    assert_eq!(receive(&mut events)["status"], "ok");
    let baseline = wait_event(&mut events, "state", |s| s["radial_open"] == false);
    assert_eq!(baseline["data"]["radial_close_seq"], 0);
    assert_eq!(baseline["data"]["quick_remap_seq"], 0);
    assert_eq!(
        server.request(json!({"op":"mock_radial","open":true}))["status"],
        "ok"
    );
    wait_event(&mut events, "radial", |d| d["open"] == true);
    assert_eq!(
        server.request(json!({"op":"set_rumble","percent":57}))["status"],
        "ok"
    );
    assert_eq!(
        server.request(json!({"op":"set_speaker_volume","percent":23}))["status"],
        "ok"
    );
    server.data(json!({"op":"profile_patch","patch":{"lightbar_mode":"Red"}}));
    wait_event(&mut events, "radial", |d| {
        d["open"] == true && d["slider_value"] == 57.0
    });
    for i in 1..=2 {
        assert_eq!(
            server.request(json!({"op":"mock_button","button":"r1","down":true}))["status"],
            "ok"
        );
        let state = wait_event(&mut events, "state", |s| s["quick_remap_seq"] == i);
        assert!(
            !state["data"]["health_warnings"]
                .to_string()
                .contains("Quick remap")
        );
        assert_eq!(
            server.data(json!({"op":"get_control_meta"}))["quick_remap_seq"],
            i
        );
        assert_eq!(
            server.request(json!({"op":"mock_button","button":"r1","down":false}))["status"],
            "ok"
        );
    }
    assert_eq!(
        server.request(json!({"op":"radial_action","action":"quick_remap"}))["status"],
        "ok"
    );
    assert_eq!(
        server.data(json!({"op":"get_control_meta"}))["quick_remap_seq"],
        3
    );
    wait_event(&mut events, "state", |s| {
        s["quick_remap_seq"] == 3 && s["radial_open"] == true
    });
    for _ in 0..2 {
        assert_eq!(
            server.request(json!({"op":"radial_action","action":"close"}))["status"],
            "ok"
        );
    }
    wait_event(&mut events, "radial", |r| r["open"] == false);
    let closed = wait_event(&mut events, "state", |s| s["radial_close_seq"] == 1);
    assert_eq!(closed["data"]["radial_open"], false);
    assert_eq!(closed["data"]["quick_remap_seq"], 3);
    assert_eq!(
        server.data(json!({"op":"get_control_meta"}))["radial_close_seq"],
        1
    );
    assert_eq!(server.ctl(&["status"])["data"]["radial_close_seq"], 1);
}
