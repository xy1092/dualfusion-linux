use super::*;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::fmt::Debug;

fn round_trip<T: Serialize + DeserializeOwned + Debug + PartialEq>(value: T) -> Value {
    let bytes = encode_line(&value).unwrap();
    assert_eq!(bytes.last(), Some(&b'\n'));
    assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 1);
    assert_eq!(decode_line::<T>(&bytes).unwrap(), value);
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn documented_requests_keep_their_flat_wire_shape() {
    // ARCHITECTURE.md §4.1. ProfileUpsert has a placeholder, tested below.
    for line in [
        r#"{"id": 1, "op": "get_state"}"#,
        r#"{"id": 2, "op": "subscribe", "topics": ["state", "radial", "telemetry", "bt_debug", "ops_log"], "telemetry_hz": 60}"#,
        r#"{"id": 3, "op": "set_mode", "mode": "xbox360", "transport": "auto"}"#,
        r#"{"id": 4, "op": "set_paused", "paused": true}"#,
        r#"{"id": 5, "op": "set_hide_physical", "enabled": true}"#,
        r#"{"id": 6, "op": "set_rumble", "percent": 80}"#,
        r#"{"id": 7, "op": "set_speaker_volume", "percent": 70}"#,
        r#"{"id": 8, "op": "set_mic_mute", "muted": true, "target": "controller"}"#,
        r#"{"id": 9, "op": "set_audio_to_haptics", "enabled": true, "gain": 1.2, "lowpass_hz": 180, "threshold": 0.05}"#,
        r#"{"id": 10, "op": "set_triggers", "scope": "profile", "sync": true, "left": {"mode": "feedback", "position": 3, "strength": 6}, "right": {"mode": "feedback", "position": 3, "strength": 6}}"#,
        r#"{"id": 11, "op": "trigger_test", "kind": "haptics_both", "duration_ms": 600}"#,
        r#"{"id": 12, "op": "profile_save_for_foreground", "name": "Ghost of Tsushima"}"#,
        r#"{"id": 14, "op": "radial_action", "action": "close"}"#,
    ] {
        let envelope = decode_line::<IpcEnvelope>(line).unwrap();
        assert_eq!(
            round_trip(envelope),
            serde_json::from_str::<Value>(line).unwrap()
        );
    }
}

fn audio() -> AudioToHapticsConfig {
    AudioToHapticsConfig {
        enabled: true,
        gain: 1.25,
        lowpass_hz: 180,
        threshold: 0.05,
        highpass_hz: Some(30),
        stereo_separation: Some(0.75),
    }
}

#[test]
fn profile_upsert_and_explicit_version() {
    let profile = ProfileDto {
        id: "steam-123".into(),
        name: "游戏\n🎮".into(),
        is_global: false,
        steam_app_ids: vec![123],
        niri_app_ids: vec!["game".into()],
        process_names: vec!["game.exe".into()],
        foreground_only: true,
        wired_mode: OutputMode::Direct,
        bt_mode: OutputMode::VirtualDs5,
        rumble_percent: 85,
        speaker_volume: -1,
        sync: false,
        left: AdaptiveTriggerDto::Off,
        right: AdaptiveTriggerDto::Raw { bytes: [255; 11] },
        audio_to_haptics: audio(),
    };
    let mut envelope = IpcEnvelope::new(13, IpcRequest::ProfileUpsert { profile });
    envelope.version = Some(ProtocolVersion::V1);
    let wire = round_trip(envelope);
    assert_eq!(wire["version"], PROTOCOL_VERSION);
    assert_eq!(wire["op"], "profile_upsert");
    assert_eq!(wire["profile"]["name"], "游戏\n🎮");
    assert_eq!(wire["profile"]["bt_mode"], "virtual_ds5");
    assert_eq!(wire["profile"]["audio_to_haptics"]["highpass_hz"], 30);
}

#[test]
fn all_trigger_effects_round_trip_with_mode_tag() {
    use AdaptiveTriggerDto::*;
    for (effect, tag) in [
        (Off, "off"),
        (
            Feedback {
                position: 3,
                strength: 4,
            },
            "feedback",
        ),
        (
            Weapon {
                position: 1,
                end_position: 7,
                strength: 5,
            },
            "weapon",
        ),
        (
            Vibration {
                position: 3,
                amplitude: 6,
                frequency_hz: 80,
            },
            "vibration",
        ),
        (MultiFeedback { strengths: [7; 10] }, "multi_feedback"),
        (
            SlopeFeedback {
                position: 1,
                end_position: 8,
                strength: 7,
                end_strength: 2,
            },
            "slope_feedback",
        ),
        (
            MultiVibration {
                amplitudes: [2; 10],
                frequency_hz: 120,
            },
            "multi_vibration",
        ),
        (Raw { bytes: [0xff; 11] }, "raw"),
    ] {
        let request = IpcRequest::SetTriggers {
            scope: TriggerScope::Global,
            sync: true,
            left: effect,
            right: effect,
        };
        let wire = round_trip(IpcEnvelope::new(1, request));
        assert_eq!(wire["left"]["mode"], tag);
        assert_eq!(wire["right"], wire["left"]);
    }
}

#[test]
fn enum_spellings_are_stable() {
    fn check<T: Copy + Serialize + DeserializeOwned + Debug + PartialEq>(pairs: &[(T, &str)]) {
        for &(variant, spelling) in pairs {
            assert_eq!(round_trip(variant), spelling);
        }
    }
    use OutputMode::*;
    check(&[
        (Direct, "direct"),
        (Xbox360, "xbox360"),
        (Ds4, "ds4"),
        (Keyboard, "keyboard"),
        (VirtualDs5, "virtual_ds5"),
    ]);
    check(&[
        (ModeTransport::Auto, "auto"),
        (ModeTransport::Usb, "usb"),
        (ModeTransport::Bluetooth, "bluetooth"),
    ]);
    check(&[(Transport::Usb, "usb"), (Transport::Bluetooth, "bluetooth")]);
    check(&[
        (ControllerModel::None, "none"),
        (ControllerModel::DualSense, "dualsense"),
        (ControllerModel::DualSenseEdge, "dualsense_edge"),
    ]);
    check(&[
        (ForegroundSource::Niri, "niri"),
        (ForegroundSource::Steam, "steam"),
        (ForegroundSource::Proc, "proc"),
    ]);
    check(&[
        (RadialSector::None, "none"),
        (RadialSector::Direct, "direct"),
        (RadialSector::Xbox360, "xbox360"),
        (RadialSector::Ds4, "ds4"),
        (RadialSector::Keyboard, "keyboard"),
        (RadialSector::VirtualDs5, "virtual_ds5"),
    ]);
    check(&[
        (SliderTarget::Rumble, "rumble"),
        (SliderTarget::SpeakerVol, "speaker_vol"),
        (SliderTarget::A2hGain, "a2h_gain"),
    ]);
    check(&[
        (TestKind::HapticsBoth, "haptics_both"),
        (TestKind::HapticsLeft, "haptics_left"),
        (TestKind::HapticsRight, "haptics_right"),
        (TestKind::Triggers, "triggers"),
    ]);
    use ScreenAnchor::*;
    check(&[
        (TopLeft, "top_left"),
        (TopCenter, "top_center"),
        (TopRight, "top_right"),
        (Center, "center"),
        (BottomLeft, "bottom_left"),
        (BottomCenter, "bottom_center"),
        (BottomRight, "bottom_right"),
    ]);
    assert_eq!(
        round_trip(MuteTarget::DefaultSystemMic),
        "default_system_mic"
    );
    assert_eq!(
        round_trip(MuteTarget::NamedTarget("mic".into())),
        json!({"named_target":"mic"})
    );
}

const BATTERY: BatteryState = BatteryState {
    percent: 75,
    charging: true,
    full: false,
};

#[test]
fn legacy_snapshot_defaults_to_standard_persona_and_no_degradation() {
    let mut wire = json!(state());
    let fields = wire.as_object_mut().unwrap();
    fields.remove("edge_persona");
    fields.remove("isolation_degraded");
    assert_eq!(
        serde_json::from_value::<DaemonStateSnapshot>(wire).unwrap(),
        state()
    );
}

fn state() -> DaemonStateSnapshot {
    DaemonStateSnapshot {
        model: ControllerModel::DualSenseEdge,
        transport: Some(Transport::Bluetooth),
        battery: Some(BATTERY),
        active_profile_id: Some("global".into()),
        editing_profile_id: None,
        wired_mode: OutputMode::Direct,
        bt_mode: OutputMode::VirtualDs5,
        effective_mode: OutputMode::VirtualDs5,
        paused: false,
        hide_physical: true,
        edge_persona: false,
        isolation_degraded: false,
        polling: PollingStats {
            hz: 250,
            p50_us: 4000,
            p95_us: 4050,
            p99_us: 4100,
            max_us: 5000,
        },
        muted: true,
        mute_target: MuteTarget::Controller,
        foreground: Some(ForegroundAppInfo {
            source: ForegroundSource::Niri,
            app_id: "app".into(),
            title: "游戏".into(),
            pid: Some(42),
        }),
        audio_to_haptics: audio(),
        health_warnings: vec!["check routing".into()],
    }
}

#[test]
fn responses_echo_id_including_errors() {
    assert_eq!(
        round_trip(IpcResponse::Ok { id: 3 }),
        json!({"id":3,"status":"ok"})
    );
    let state = round_trip(IpcResponse::State {
        id: 1,
        data: state(),
    });
    assert_eq!(state["id"], 1);
    assert_eq!(state["status"], "state");
    assert_eq!(state["data"]["polling"]["p99_us"], 4100);
    let error = round_trip(IpcResponse::Error {
        id: u64::MAX,
        code: "busy".into(),
        message: "line1\r\nline2".into(),
    });
    assert_eq!(
        error,
        json!({"status":"error","id":u64::MAX,"code":"busy","message":"line1\r\nline2"})
    );
}

#[test]
fn event_tags_match_subscription_topics() {
    use RadialAction::*;
    let radial = RadialStateSnapshot {
        open: true,
        anchor: ScreenAnchor::BottomRight,
        highlighted_sector: RadialSector::None,
        right_stick_angle_deg: 45.0,
        right_stick_magnitude: 0.5,
        slider_target: SliderTarget::SpeakerVol,
        slider_value: 80.0,
        battery: Some(BATTERY),
        quick_actions: vec![
            Open,
            Close,
            Confirm,
            QuickRemap,
            TogglePause,
            ToggleHidePhysical,
            SaveForForeground,
        ],
    };
    let telemetry = TelemetrySnapshot {
        lx: 0,
        ly: 1,
        rx: 128,
        ry: 255,
        l2: 32,
        r2: 45,
        buttons: 0xff0000,
        gyro: [-1, 2, 3],
        accel: [i16::MIN, 0, i16::MAX],
        touch: [
            TouchPoint {
                active: true,
                id: 1,
                x: 1919,
                y: 1079,
            },
            TouchPoint {
                active: false,
                id: 2,
                x: 0,
                y: 0,
            },
        ],
        left_trigger: AdaptiveTriggerDto::Off,
        right_trigger: AdaptiveTriggerDto::Feedback {
            position: 1,
            strength: 3,
        },
        polling_histogram: vec![1, 10, 5],
    };
    let debug = BtDebugSnapshot {
        packets_31: 1,
        packets_32: 2,
        packets_36: 3,
        mic_packets: 4,
        haptic_peak_pct: 25,
        audio_peak_pct: 80,
        mic_peak_pct: 91,
        opus_version: "libopus".into(),
        write_errors: 0,
    };
    let log = OpsLogEntry {
        timestamp_us: 123,
        raw_input: "L1".into(),
        mapped_output: "Space".into(),
    };
    for (event, topic) in [
        (IpcEvent::State(state()), Topic::State),
        (IpcEvent::Radial(radial), Topic::Radial),
        (IpcEvent::Telemetry(telemetry), Topic::Telemetry),
        (IpcEvent::BtDebug(debug), Topic::BtDebug),
        (IpcEvent::OpsLog(log), Topic::OpsLog),
    ] {
        let wire = round_trip(event);
        assert_eq!(wire["topic"], round_trip(topic));
        assert!(wire["data"].is_object());
        assert!(wire.get("id").is_none());
    }
}

#[test]
fn line_limit_is_in_bytes_and_includes_terminator() {
    let s = "🎮".repeat((MAX_LINE_BYTES - 4) / 4) + "x";
    let bytes = encode_line(&s).unwrap();
    assert_eq!(bytes.len(), MAX_LINE_BYTES);
    assert_eq!(decode_line::<String>(&bytes).unwrap(), s);
    assert!(encode_line(&(s + "a")).is_err());
    let mut too_long = bytes;
    too_long.insert(0, b' ');
    assert!(decode_line::<String>(too_long).is_err());
}

#[test]
fn one_utf8_record_only() {
    let request = IpcEnvelope::new(42, IpcRequest::GetState);
    let line = r#"{"id":42,"op":"get_state"}"#;
    for ending in ["", "\n", "\r\n"] {
        assert_eq!(
            decode_line::<IpcEnvelope>(format!("{line}{ending}")).unwrap(),
            request
        );
    }
    for invalid in [
        "",
        "\n",
        "{}\n{}",
        "{}\n\n",
        "{\r}",
        "{\n}",
        "{}\r",
        "{} {}",
        "null trailing",
    ] {
        assert!(decode_line::<Value>(invalid).is_err(), "{invalid:?}");
    }
    assert!(
        decode_line::<IpcEnvelope>(b"{\"id\":1,\"op\":\"get_state\",\"ignored\":\"\xff\"}")
            .is_err()
    );
}

#[test]
fn malformed_requests_and_mismatched_payloads_fail() {
    for invalid in [
        r#"{"op":"get_state"}"#,
        r#"{"id":1,"op":"unknown"}"#,
        r#"{"version":"v2","id":1,"op":"get_state"}"#,
        r#"{"id":1,"op":"set_paused","paused":1}"#,
        r#"{"id":1,"op":"set_mode","mode":"virtual_ds5","transport":"wifi"}"#,
        r#"{"id":1,"op":"subscribe","topics":["other"],"telemetry_hz":60}"#,
        r#"{"id":1,"op":"set_rumble","percent":256}"#,
    ] {
        assert!(decode_line::<IpcEnvelope>(invalid).is_err(), "{invalid}");
    }
    assert!(decode_line::<IpcEvent>(r#"{"topic":"bt_debug","data":{}}"#).is_err());
    assert!(decode_line::<AdaptiveTriggerDto>(r#"{"mode":"raw","bytes":[1]}"#).is_err());
}
