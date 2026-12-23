//! One-shot commands print the v1 reply. Streams print one JSON event per line.
use dualfusion_ipc::{MAX_LINE_BYTES, decode_line, encode_line};
use serde_json::{Value, json};
use std::{
    env,
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    time::Duration,
};

const HELP: &str = "dualfusionctl [--socket PATH] COMMAND
  status | watch [topic,...] | bench | bt-debug | poll-info | overclock on|off|status
  mute-target controller|default|NODE_NAME | audio-route speaker|headset
  mode direct|xbox360|ds4|keyboard|virtual-ds5 [usb|bluetooth|auto]
  pause | resume | hide on|off | edge-persona on|off | rumble 0..100 | speaker 0..100 | mute on|off
  xbox-impulse on|off [--strength 0..100]
  a2h on|off [--gain GAIN] [--lowpass-hz HZ] [--highpass-hz HZ]
             [--threshold 0..1] [--stereo-separation 0..1]
  test haptics-left|haptics-right|haptics-both|speaker|trigger
  settings show|reset | health | diag-report | ops-log [--clear]
  profile list | profile save-fg [NAME] | profile show|reset|desktop-preset [ID]
  profile select|delete ID | profile export [ID] | profile import FILE
  mock transport usb|bluetooth | mock button NAME down|up
  mock stick left|right X Y   (0..255; center 128)
  mock radial open|close | mock bt 0x31|0x32|0x36|0xd4";

fn toggle(s: &str) -> Result<bool, &'static str> {
    match s {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err("expected on or off"),
    }
}
fn byte(s: &str) -> Result<u8, &'static str> {
    s.parse().map_err(|_| "expected 0..255")
}
fn percent(s: &str) -> Result<u8, &'static str> {
    let value = byte(s)?;
    if value > 100 {
        return Err("percent exceeds 100");
    }
    Ok(value)
}
fn command(args: &[&str]) -> Result<Value, &'static str> {
    let mut v = match args {
        ["status"] => json!({"op":"get_state"}),
        ["bt-debug"] => json!({"op":"get_bt_debug"}),
        ["poll-info"] | ["overclock", "status"] => json!({"op":"poll_info"}),
        ["overclock", toggle_arg] => json!({"op":"set_usb_polling","enabled":toggle(toggle_arg)?}),
        ["audio-route", route @ ("speaker" | "headset")] => {
            json!({"op":"audio_route","headset":*route=="headset"})
        }
        ["mute-target", name] => {
            let target = match *name {
                "controller" => json!("controller"),
                "default" | "default-system-mic" => json!("default_system_mic"),
                _ => json!({"named_target":name}),
            };
            json!({"op":"mute_target","target":target})
        }
        ["bench"] => json!({"op":"subscribe","topics":["state","telemetry"],"telemetry_hz":10}),
        ["watch"] | ["watch", _] => {
            let topics = args
                .get(1)
                .copied()
                .unwrap_or("state,radial,telemetry,bt_debug,ops_log")
                .split(',')
                .collect::<Vec<_>>();
            json!({"op":"subscribe","topics":topics,"telemetry_hz":60})
        }
        ["mode", mode] | ["mode", mode, _] => {
            let mode = mode.replace('-', "_");
            if !matches!(
                mode.as_str(),
                "direct" | "xbox360" | "ds4" | "keyboard" | "virtual_ds5"
            ) {
                return Err("invalid mode");
            }
            json!({"op":"set_mode","mode":mode,"transport":args.get(2).unwrap_or(&"auto")})
        }
        ["pause"] | ["resume"] => json!({"op":"set_paused","paused":args[0]=="pause"}),
        ["edge-persona", t] => json!({"op":"profile_patch","patch":{"edge_persona":toggle(t)?}}),
        ["xbox-impulse", t] | ["xbox-impulse", t, "--strength", _] => {
            let mut patch = json!({"xbox_impulse_triggers": toggle(t)?});
            if let Some(s) = args.get(3) {
                patch["xbox_impulse_strength"] = percent(s)?.into();
            }
            json!({"op":"profile_patch", "patch":patch})
        }
        ["hide", t] => json!({"op":"set_hide_physical","enabled":toggle(t)?}),
        ["rumble" | "speaker", s] => {
            let percent = percent(s)?;
            let op = if args[0] == "rumble" {
                "set_rumble"
            } else {
                "set_speaker_volume"
            };
            json!({"op":op,"percent":percent})
        }
        ["mute", t] => json!({"op":"set_mic_mute","muted":toggle(t)?}),
        ["a2h", t, options @ ..] => {
            let mut config = json!({"op":"set_audio_to_haptics","enabled":toggle(t)?,"gain":1.0,"lowpass_hz":180,"threshold":0.02});
            let (pairs, remainder) = options.as_chunks::<2>();
            if !remainder.is_empty() {
                return Err("missing a2h option value");
            }
            for &[key, value] in pairs {
                let field = match key {
                    "--gain" => "gain",
                    "--threshold" => "threshold",
                    "--stereo-separation" => "stereo_separation",
                    "--lowpass-hz" => "lowpass_hz",
                    "--highpass-hz" => "highpass_hz",
                    _ => return Err("unknown a2h option"),
                };
                config[field] = if field.ends_with("_hz") {
                    value
                        .parse::<u16>()
                        .map_err(|_| "invalid frequency")?
                        .into()
                } else {
                    let v = value.parse::<f32>().map_err(|_| "invalid a2h value")?;
                    if !v.is_finite() || v < 0.0 || (field != "gain" && v > 1.0) {
                        return Err("invalid a2h value");
                    }
                    v.into()
                };
            }
            config
        }
        ["test", "speaker"] => json!({"op":"speaker_test","duration_ms":600}),
        ["test", kind] => {
            let kind = match *kind {
                "haptics-left" => "haptics_left",
                "haptics-right" => "haptics_right",
                "haptics-both" => "haptics_both",
                "trigger" => "triggers",
                _ => return Err("invalid test"),
            };
            json!({"op":"trigger_test","kind":kind,"duration_ms":600})
        }
        ["settings", "show"] => json!({"op":"get_app_settings"}),
        ["settings", "reset"] => json!({"op":"reset_app_settings"}),
        ["health"] => json!({"op":"get_system_health"}),
        ["diag-report"] => json!({"op":"get_diagnostics_report"}),
        ["ops-log"] => json!({"op":"get_ops_log"}),
        ["ops-log", "--clear"] => json!({"op":"clear_ops_log"}),
        ["profile", "import", file] => {
            let json = std::fs::read_to_string(file).map_err(|_| "cannot read profile file")?;
            json!({"op":"profile_import","json":json})
        }
        ["profile", "list"] => json!({"op":"profile_list"}),
        ["profile", action @ ("select" | "delete"), id] => {
            json!({"op":format!("profile_{action}"),"profile_id":id})
        }
        ["profile", "save-fg", name @ ..] => {
            json!({"op":"profile_save_for_foreground","name":if name.is_empty(){"Foreground".into()}else{name.join(" ")}})
        }
        ["profile", action, rest @ ..] if rest.len() <= 1 => {
            let op = match *action {
                "export" => "profile_export",
                "show" => "profile_get",
                "reset" => "profile_reset",
                "desktop-preset" => "profile_apply_desktop_preset",
                _ => return Err(HELP),
            };
            json!({"op":op,"profile_id":rest.first()})
        }
        ["mock", "transport", transport] => json!({"op":"mock_transport","transport":transport}),
        ["mock", "button", button, edge @ ("down" | "up")] => {
            json!({"op":"mock_button","button":button,"down":*edge=="down"})
        }
        ["mock", "stick", stick, x, y] => {
            json!({"op":"mock_stick","stick":stick,"x":byte(x)?,"y":byte(y)?})
        }
        ["mock", "radial", action @ ("open" | "close")] => {
            json!({"op":"mock_radial","open":*action=="open"})
        }
        ["mock", "bt", id] => {
            let report =
                u8::from_str_radix(id.trim_start_matches("0x"), 16).map_err(|_| "invalid BT id")?;
            json!({"op":"mock_bt","report":report})
        }
        _ => return Err(HELP),
    };
    v["id"] = 1.into();
    Ok(v)
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() || args.iter().any(|s| s == "--help" || s == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let socket = if let Some(i) = args.iter().position(|s| s == "--socket") {
        if i + 1 == args.len() {
            return Err("missing socket path".into());
        }
        let p = PathBuf::from(&args[i + 1]);
        args.drain(i..=i + 1);
        p
    } else {
        PathBuf::from(env::var_os("XDG_RUNTIME_DIR").ok_or("set XDG_RUNTIME_DIR or --socket")?)
            .join("dualfusion.sock")
    };
    let request = command(&args.iter().map(String::as_str).collect::<Vec<_>>())?;
    let watch = request["op"] == "subscribe";
    let mut stream = UnixStream::connect(socket)?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))?;
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.write_all(&encode_line(&request)?)?;
    let mut reader = BufReader::new(stream);
    let mut line = Vec::new();
    let mut stdout = io::stdout().lock();
    let started = std::time::Instant::now();
    loop {
        line.clear();
        reader
            .by_ref()
            .take(MAX_LINE_BYTES as u64)
            .read_until(b'\n', &mut line)?;
        if line.last() != Some(&b'\n') {
            return Err("incomplete or oversized daemon response".into());
        }
        let wire: Value = decode_line(&line)?;
        if wire["status"] == "error" {
            return Err(wire["message"]
                .as_str()
                .unwrap_or("daemon error")
                .to_owned()
                .into());
        }
        if request["op"] == "profile_export" {
            writeln!(
                stdout,
                "{}",
                wire["data"]["json"]
                    .as_str()
                    .ok_or("missing profile JSON")?
            )?;
            return Ok(());
        }
        if request["op"] == "set_usb_polling" {
            if wire["data"]["pending"] == true {
                if started.elapsed() > Duration::from_secs(120) {
                    return Err("polling change still pending; check overclock status".into());
                }
                std::thread::sleep(Duration::from_millis(200));
                reader
                    .get_mut()
                    .write_all(&encode_line(&command(&["poll-info"])?)?)?;
                continue;
            }
            if let Some(error) = wire["data"]["toggle_error"].as_str() {
                return Err(error.to_owned().into());
            }
        }
        if (!watch || wire.get("topic").is_some())
            && let Err(e) = stdout.write_all(&line).and_then(|_| stdout.flush())
        {
            if e.kind() == io::ErrorKind::BrokenPipe {
                return Ok(());
            }
            return Err(e.into());
        }
        if !watch {
            return Ok(());
        }
        reader.get_ref().set_read_timeout(None)?;
    }
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("dualfusionctl: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_and_profile_targets_keep_the_request_id_numeric() {
        assert_eq!(
            command(&["profile", "select", "game"]).unwrap(),
            json!({"id":1,"op":"profile_select","profile_id":"game"})
        );
        assert_eq!(
            command(&["profile", "show"]).unwrap()["profile_id"],
            Value::Null
        );
        assert_eq!(
            command(&["profile", "desktop-preset", "game"]).unwrap()["op"],
            "profile_apply_desktop_preset"
        );
        assert_eq!(
            command(&["settings", "reset"]).unwrap()["op"],
            "reset_app_settings"
        );
        assert_eq!(
            command(&["ops-log", "--clear"]).unwrap()["op"],
            "clear_ops_log"
        );
        assert!(command(&["profile", "delete"]).is_err());
        assert!(command(&["profile", "reset", "a", "b"]).is_err());
        assert!(command(&["ops-log", "--other"]).is_err());
    }

    #[test]
    fn xbox_impulse_patch_preserves_omitted_strength() {
        assert_eq!(
            command(&["xbox-impulse", "off"]).unwrap()["patch"],
            json!({"xbox_impulse_triggers":false})
        );
        let request = command(&["xbox-impulse", "on", "--strength", "100"]).unwrap();
        assert_eq!(request["op"], "profile_patch");
        assert_eq!(
            request["patch"],
            json!({"xbox_impulse_triggers":true,"xbox_impulse_strength":100})
        );
        assert!(command(&["xbox-impulse", "on", "--strength", "101"]).is_err());
        assert!(command(&["xbox-impulse", "on", "--strength"]).is_err());
        assert!(command(&["xbox-impulse", "bad"]).is_err());
    }

    #[test]
    fn wire_names_and_ranges() {
        assert_eq!(
            command(&["mode", "virtual-ds5"]).unwrap()["mode"],
            "virtual_ds5"
        );
        assert_eq!(command(&["mock", "bt", "0xd4"]).unwrap()["report"], 212);
        assert!(command(&["rumble", "101"]).is_err());
        assert!(command(&["a2h", "on", "--gain", "NaN"]).is_err());
        assert!(command(&["mock", "stick", "right", "256", "0"]).is_err());
    }
}
