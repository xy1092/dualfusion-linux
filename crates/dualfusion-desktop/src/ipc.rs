use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::{Map, Value, json};

const MAX_LINE: usize = dualfusion_ipc::MAX_LINE_BYTES;
const IO_TIMEOUT: Duration = Duration::from_secs(2);
const START_HINT: &str = "systemctl --user start dualfusiond.service";

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub fn default_socket_path() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    dir.join("dualfusion.sock")
}

fn error_reply(code: &str, message: impl Into<String>) -> Value {
    json!({ "status": "error", "code": code, "message": message.into() })
}

fn offline_reply(message: impl Into<String>) -> Value {
    json!({
        "status": "error",
        "code": "offline",
        "message": message.into(),
        "online": false,
        "hint": START_HINT,
    })
}

fn exchange(socket: &Path, request: &Value, topic: Option<&str>) -> Value {
    let mut line = match serde_json::to_vec(request) {
        Ok(bytes) => bytes,
        Err(e) => return error_reply("protocol", e.to_string()),
    };
    line.push(b'\n');
    if line.len() > MAX_LINE {
        return error_reply("too_large", "Request exceeds the v1 line limit");
    }

    let mut stream = match UnixStream::connect(socket) {
        Ok(s) => s,
        Err(e) => return offline_reply(e.to_string()),
    };
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
    if let Err(e) = stream.write_all(&line).and_then(|()| stream.flush()) {
        return offline_reply(e.to_string());
    }

    let req_id = request.get("id").and_then(Value::as_u64);
    let op = request.get("op").and_then(Value::as_str).unwrap_or("");
    let mut reader = BufReader::new(stream);
    let mut raw = Vec::new();
    let mut acknowledged = false;
    let mut event: Option<Value> = None;

    loop {
        raw.clear();
        let n = match reader.read_until(b'\n', &mut raw) {
            Ok(0) => return offline_reply("Daemon closed the connection"),
            Ok(n) => n,
            Err(e) => return offline_reply(e.to_string()),
        };
        if n > MAX_LINE || !raw.ends_with(b"\n") {
            return error_reply("protocol", "Invalid NDJSON frame length or terminator");
        }
        let frame: Value = match serde_json::from_slice::<Value>(&raw) {
            Ok(v) if v.is_object() => v,
            Ok(_) => return error_reply("protocol", "Expected a JSON object"),
            Err(e) => return error_reply("protocol", e.to_string()),
        };

        if let Some(frame_topic) = frame.get("topic").and_then(Value::as_str) {
            if topic != Some(frame_topic) {
                continue;
            }
            match frame.get("data") {
                Some(data) if data.is_object() => event = Some(data.clone()),
                _ => return error_reply("protocol", "Invalid topic payload"),
            }
        } else if frame.get("id").and_then(Value::as_u64) == req_id {
            let status = frame.get("status").and_then(Value::as_str).unwrap_or("");
            if status == "error" {
                return frame;
            }
            if topic.is_some() {
                if status != "ok" {
                    return error_reply("protocol", "Invalid subscription response");
                }
                acknowledged = true;
            } else {
                if op == "get_state" {
                    if status != "state" || !frame.get("data").is_some_and(Value::is_object) {
                        return error_reply("protocol", "Invalid state response");
                    }
                } else if status != "ok" {
                    return error_reply("protocol", "Invalid command response");
                }
                return frame;
            }
        }

        if acknowledged && let Some(ev) = event {
            return json!({ "status": "ok", "data": ev });
        }
    }
}

pub fn rpc(socket: &Path, op: &str, mut args: Map<String, Value>, topic: Option<&str>) -> Value {
    args.insert("id".into(), json!(NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    args.insert("version".into(), json!("v1"));
    args.insert("op".into(), json!(op));
    exchange(socket, &Value::Object(args), topic)
}

fn systemctl_user(action: &str, unit: &str) -> Option<i32> {
    Command::new("systemctl")
        .args(["--user", action, unit])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()
        .and_then(|s| s.code())
}

fn profile_args(profile_id: Option<&Value>) -> Map<String, Value> {
    let mut map = Map::new();
    if let Some(id) = profile_id
        && !id.is_null()
    {
        map.insert("profile_id".into(), id.clone());
    }
    map
}

/// Dispatch a frontend RPC method call (same wire surface as ui/steamos-decky/main.py).
pub fn dispatch(socket: &Path, method: &str, args: &[Value]) -> Value {
    let arg = |i: usize| args.get(i);
    match method {
        "get_state" => rpc(socket, "get_state", Map::new(), None),
        "get_control_meta" => rpc(socket, "get_control_meta", Map::new(), None),
        "poll_info" => rpc(socket, "poll_info", Map::new(), None),
        "set_usb_polling" => {
            let mut m = Map::new();
            m.insert("enabled".into(), arg(0).cloned().unwrap_or(json!(false)));
            rpc(socket, "set_usb_polling", m, None)
        }
        "get_daemon_health" => {
            let reply = rpc(socket, "get_state", Map::new(), None);
            if reply.get("status").and_then(Value::as_str) == Some("error") {
                return reply;
            }
            let warnings = reply
                .pointer("/data/health_warnings")
                .cloned()
                .unwrap_or_else(|| json!([]));
            let overlay = match systemctl_user("is-active", "dualfusion-overlay.service") {
                Some(0) => "active",
                Some(3) => "inactive",
                _ => "unknown",
            };
            json!({ "status": "ok", "online": true, "warnings": warnings, "overlay": overlay })
        }
        "start_daemon" => {
            if systemctl_user("start", "dualfusiond.service") != Some(0) {
                return json!({
                    "status": "error",
                    "code": "start_failed",
                    "message": "Check the DualFusion user service",
                    "hint": START_HINT,
                });
            }
            rpc(socket, "get_state", Map::new(), None)
        }
        "get_axes" => {
            let mut m = Map::new();
            m.insert("topics".into(), json!(["telemetry"]));
            m.insert("telemetry_hz".into(), json!(15));
            rpc(socket, "subscribe", m, Some("telemetry"))
        }
        "get_bt_debug" => {
            let mut m = Map::new();
            m.insert("topics".into(), json!(["bt_debug"]));
            m.insert("telemetry_hz".into(), json!(1));
            rpc(socket, "subscribe", m, Some("bt_debug"))
        }
        "set_mode" => {
            let mut m = Map::new();
            m.insert("mode".into(), arg(0).cloned().unwrap_or(json!("direct")));
            m.insert("transport".into(), arg(1).cloned().unwrap_or(json!("auto")));
            rpc(socket, "set_mode", m, None)
        }
        "set_paused" => {
            let mut m = Map::new();
            m.insert("paused".into(), arg(0).cloned().unwrap_or(json!(false)));
            rpc(socket, "set_paused", m, None)
        }
        "set_hide_physical" => {
            let mut m = Map::new();
            m.insert("enabled".into(), arg(0).cloned().unwrap_or(json!(false)));
            rpc(socket, "set_hide_physical", m, None)
        }
        "set_rumble" => {
            let mut m = Map::new();
            m.insert("percent".into(), arg(0).cloned().unwrap_or(json!(100)));
            rpc(socket, "set_rumble", m, None)
        }
        "set_speaker_volume" => {
            let mut m = Map::new();
            m.insert("percent".into(), arg(0).cloned().unwrap_or(json!(100)));
            rpc(socket, "set_speaker_volume", m, None)
        }
        "mute_target" => {
            let mut m = Map::new();
            m.insert(
                "target".into(),
                arg(0).cloned().unwrap_or(json!("controller")),
            );
            rpc(socket, "mute_target", m, None)
        }
        "set_mic_mute" => {
            let mut m = Map::new();
            m.insert("muted".into(), arg(0).cloned().unwrap_or(json!(false)));
            m.insert(
                "target".into(),
                arg(1).cloned().unwrap_or(json!("controller")),
            );
            rpc(socket, "set_mic_mute", m, None)
        }
        "set_audio_to_haptics" => {
            let mut m = Map::new();
            m.insert("enabled".into(), arg(0).cloned().unwrap_or(json!(false)));
            m.insert("gain".into(), arg(1).cloned().unwrap_or(json!(1.0)));
            m.insert("lowpass_hz".into(), arg(2).cloned().unwrap_or(json!(180)));
            m.insert("threshold".into(), arg(3).cloned().unwrap_or(json!(0.02)));
            if let Some(hp) = arg(4)
                && !hp.is_null()
            {
                m.insert("highpass_hz".into(), hp.clone());
            }
            if let Some(sep) = arg(5)
                && !sep.is_null()
            {
                m.insert("stereo_separation".into(), sep.clone());
            }
            rpc(socket, "set_audio_to_haptics", m, None)
        }
        "set_triggers" => {
            let mut m = Map::new();
            m.insert("scope".into(), arg(0).cloned().unwrap_or(json!("profile")));
            m.insert("sync".into(), arg(1).cloned().unwrap_or(json!(true)));
            m.insert(
                "left".into(),
                arg(2).cloned().unwrap_or(json!({"mode": "off"})),
            );
            m.insert(
                "right".into(),
                arg(3).cloned().unwrap_or(json!({"mode": "off"})),
            );
            rpc(socket, "set_triggers", m, None)
        }
        "clear_global_triggers" => rpc(socket, "clear_global_triggers", Map::new(), None),
        "trigger_test" => {
            let mut m = Map::new();
            m.insert(
                "kind".into(),
                arg(0).cloned().unwrap_or(json!("haptics_both")),
            );
            m.insert("duration_ms".into(), arg(1).cloned().unwrap_or(json!(600)));
            rpc(socket, "trigger_test", m, None)
        }
        "speaker_test" => {
            let mut m = Map::new();
            m.insert("duration_ms".into(), arg(0).cloned().unwrap_or(json!(600)));
            rpc(socket, "speaker_test", m, None)
        }
        "profile_save_for_foreground" => {
            let mut m = Map::new();
            m.insert("name".into(), arg(0).cloned().unwrap_or(json!("Game")));
            rpc(socket, "profile_save_for_foreground", m, None)
        }
        "profile_list" => rpc(socket, "profile_list", Map::new(), None),
        "get_app_settings" => rpc(socket, "get_app_settings", Map::new(), None),
        "set_app_settings" => {
            let mut m = Map::new();
            m.insert("patch".into(), arg(0).cloned().unwrap_or(json!({})));
            rpc(socket, "set_app_settings", m, None)
        }
        "reset_app_settings" => rpc(socket, "reset_app_settings", Map::new(), None),
        "profile_get" => rpc(socket, "profile_get", profile_args(arg(0)), None),
        "profile_export" => rpc(socket, "profile_export", profile_args(arg(0)), None),
        "profile_import" => {
            let mut m = Map::new();
            m.insert("json".into(), arg(0).cloned().unwrap_or(json!("")));
            if let Some(id) = arg(1)
                && !id.is_null()
            {
                m.insert("target_profile_id".into(), id.clone());
            }
            rpc(socket, "profile_import", m, None)
        }
        "profile_patch" => {
            let mut m = profile_args(arg(1));
            m.insert("patch".into(), arg(0).cloned().unwrap_or(json!({})));
            rpc(socket, "profile_patch", m, None)
        }
        "profile_select" => {
            let mut m = Map::new();
            m.insert("profile_id".into(), arg(0).cloned().unwrap_or(json!("")));
            rpc(socket, "profile_select", m, None)
        }
        "profile_delete" => {
            let mut m = Map::new();
            m.insert("profile_id".into(), arg(0).cloned().unwrap_or(json!("")));
            rpc(socket, "profile_delete", m, None)
        }
        "profile_apply_desktop_preset" => rpc(
            socket,
            "profile_apply_desktop_preset",
            profile_args(arg(0)),
            None,
        ),
        "profile_clear_keyboard_preset" => rpc(
            socket,
            "profile_clear_keyboard_preset",
            profile_args(arg(0)),
            None,
        ),
        "profile_reset" => rpc(socket, "profile_reset", profile_args(arg(0)), None),
        "calibrate_gyro" => {
            let mut m = Map::new();
            m.insert("reset".into(), arg(0).cloned().unwrap_or(json!(false)));
            rpc(socket, "calibrate_gyro", m, None)
        }
        "get_system_health" => rpc(socket, "get_system_health", Map::new(), None),
        "get_ops_log" => {
            let mut m = Map::new();
            if let Some(limit) = arg(0)
                && !limit.is_null()
            {
                m.insert("limit".into(), limit.clone());
            }
            rpc(socket, "get_ops_log", m, None)
        }
        "clear_ops_log" => rpc(socket, "clear_ops_log", Map::new(), None),
        "get_diagnostics_report" => rpc(socket, "get_diagnostics_report", Map::new(), None),
        "set_audio_route" => {
            let mut m = Map::new();
            m.insert("headset".into(), arg(0).cloned().unwrap_or(json!(false)));
            rpc(socket, "audio_route", m, None)
        }
        other => error_reply("unknown_method", format!("Unknown RPC method: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;
    use std::thread;

    #[test]
    fn offline_socket_returns_structured_error() {
        let missing = PathBuf::from("/tmp/dualfusion-definitely-missing-test.sock");
        let reply = dispatch(&missing, "get_state", &[]);
        assert_eq!(reply["status"], "error");
        assert_eq!(reply["code"], "offline");
        assert_eq!(reply["online"], false);
    }

    #[test]
    fn roundtrip_state_and_subscription() {
        let path = std::env::temp_dir().join(format!("df-desktop-ipc-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path).unwrap();
        let server = thread::spawn(move || {
            for i in 0..2 {
                let (mut conn, _) = listener.accept().unwrap();
                let mut line = String::new();
                BufReader::new(&conn).read_line(&mut line).unwrap();
                let req: Value = serde_json::from_str(&line).unwrap();
                let id = req["id"].as_u64().unwrap();
                if i == 0 {
                    let resp = json!({"id": id, "status": "state", "data": {"model": "dualsense"}});
                    writeln!(conn, "{resp}").unwrap();
                } else {
                    writeln!(conn, "{}", json!({"id": id, "status": "ok"})).unwrap();
                    writeln!(
                        conn,
                        "{}",
                        json!({"topic": "telemetry", "data": {"lx": 128, "ly": 128}})
                    )
                    .unwrap();
                }
            }
        });
        let st = dispatch(&path, "get_state", &[]);
        assert_eq!(st["status"], "state");
        assert_eq!(st["data"]["model"], "dualsense");
        let ax = dispatch(&path, "get_axes", &[]);
        assert_eq!(ax["status"], "ok");
        assert_eq!(ax["data"]["lx"], 128);
        server.join().unwrap();
        let _ = std::fs::remove_file(&path);
    }
}
