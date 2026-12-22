use super::*;
use dualfusion_ipc::{
    AudioToHapticsConfig, BatteryState, ControllerModel, DaemonStateSnapshot, MuteTarget,
    PollingStats, RadialStateSnapshot, Transport,
};
use std::os::unix::net::UnixListener;

fn radial() -> IpcEvent {
    IpcEvent::Radial(RadialStateSnapshot {
        open: true,
        anchor: ScreenAnchor::BottomRight,
        highlighted_sector: RadialSector::VirtualDs5,
        right_stick_angle_deg: 54.0,
        right_stick_magnitude: 0.9,
        slider_target: SliderTarget::A2hGain,
        slider_value: 2.0,
        battery: None,
        quick_actions: vec![],
    })
}

fn state() -> DaemonStateSnapshot {
    DaemonStateSnapshot {
        model: ControllerModel::DualSenseEdge,
        transport: Some(Transport::Usb),
        battery: Some(BatteryState {
            percent: 50,
            charging: false,
            full: false,
        }),
        active_profile_id: Some("default".into()),
        editing_profile_id: None,
        wired_mode: OutputMode::Direct,
        bt_mode: OutputMode::Ds4,
        effective_mode: OutputMode::Direct,
        paused: false,
        hide_physical: false,
        edge_persona: false,
        isolation_degraded: false,
        polling: PollingStats {
            hz: 1000,
            p50_us: 1000,
            p95_us: 1000,
            p99_us: 1000,
            max_us: 1000,
        },
        muted: false,
        mute_target: MuteTarget::Controller,
        foreground: None,
        audio_to_haptics: AudioToHapticsConfig {
            enabled: false,
            gain: 1.0,
            lowpass_hz: 180,
            threshold: 0.02,
            highpass_hz: None,
            stereo_separation: None,
        },
        health_warnings: vec![],
    }
}

const ENABLED: &[u8] = br#"{"id":2,"status":"ok","data":{"hud_enabled":true,"hud_anchor":"top_left","radial_anchor":"center"}}
"#;
const DISABLED: &[u8] = br#"{"id":2,"status":"ok","data":{"other":{"hud_enabled":true},"label":"a, \"b","hud_anchor":"bottom_right","hud_enabled":false,"radial_anchor":"top_right"}}
"#;

#[test]
fn disabling_cancels_notices_but_keeps_wheel_and_tracks_state() {
    let mut model = Model::default();
    let now = Instant::now();
    model.settings(ENABLED).unwrap();
    let mut state = state();
    model.event(IpcEvent::State(state.clone()), now);
    assert!(model.scene.toast.is_some());
    model.settings(DISABLED).unwrap();
    assert_eq!(model.scene.toast, None);
    assert_eq!(model.scene.radial_anchor, ScreenAnchor::TopRight);
    state.battery.as_mut().unwrap().percent = 10;
    model.event(IpcEvent::State(state.clone()), now);
    state.active_profile_id = None;
    model.event(IpcEvent::State(state.clone()), now);
    state.paused = true;
    model.event(IpcEvent::State(state.clone()), now);
    assert_eq!(model.scene.toast, None);
    model.event(radial(), now);
    assert_eq!(model.scene.frame.wheel_alpha, 1.0);
    model.settings(ENABLED).unwrap();
    model.event(IpcEvent::State(state), now);
    assert_eq!(model.scene.toast, None);
    let IpcEvent::Radial(mut closed) = radial() else {
        unreachable!()
    };
    closed.open = false;
    closed.anchor = ScreenAnchor::BottomLeft;
    model.event(IpcEvent::Radial(closed), now);
    assert_eq!(model.scene.hud_anchor, ScreenAnchor::TopLeft);
    assert_eq!(model.scene.radial_anchor, ScreenAnchor::BottomRight);
}

#[test]
fn notices_are_edge_triggered_not_restarted_by_polling() {
    let mut model = Model::default();
    model.settings(ENABLED).unwrap();
    let start = Instant::now();
    let mut state = state();
    model.event(IpcEvent::State(state.clone()), start);
    let later = start + Duration::from_secs(3);
    state.polling.hz = 999;
    model.event(IpcEvent::State(state.clone()), later);
    assert_eq!(model.scene.toast, Some(start));
    state.active_profile_id = Some("racer".into());
    model.event(IpcEvent::State(state.clone()), later);
    assert_eq!(model.scene.frame.notice, Notice::Profile);
    assert_eq!(model.scene.toast, Some(later));
    state.battery.as_mut().unwrap().percent = 15;
    model.event(IpcEvent::State(state.clone()), later);
    assert_eq!(model.scene.frame.notice, Notice::Battery);
    state.battery.as_mut().unwrap().percent = 10;
    let next = later + Duration::from_secs(2);
    model.event(IpcEvent::State(state.clone()), next);
    assert_eq!(model.scene.toast, Some(later));
    state.effective_mode = OutputMode::Xbox360;
    model.event(IpcEvent::State(state), next);
    assert_eq!(model.scene.toast, Some(next));
    assert_eq!(model.scene.frame.notice, Notice::Mode);
    model.event(radial(), next);
    assert_eq!(model.scene.frame.slider, 0.5);
    assert_eq!(model.scene.frame.pop, [0.0, 0.0, 1.0, 0.0, 0.0]);
}

#[test]
fn subscription_is_bounded_and_repeated_after_restart() {
    let path = std::env::temp_dir().join(format!("df-overlay-{}.sock", std::process::id()));
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let client = connect(path.clone()).unwrap();
    let limit = Instant::now() + Duration::from_secs(5);
    let settings_request = |reader: &mut BufReader<&UnixStream>| {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), r#"{"id":2,"op":"get_app_settings"}"#);
    };
    let accept = || loop {
        if let Ok((mut conn, _)) = listener.accept() {
            conn.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            let mut buf = String::new();
            let mut reader = BufReader::new(&conn);
            settings_request(&mut reader);
            reader.read_line(&mut buf).unwrap();
            conn.write_all(ENABLED).unwrap();
            assert_eq!(
                decode_line::<IpcEnvelope>(&buf).unwrap().request,
                IpcRequest::Subscribe {
                    topics: vec![Topic::State, Topic::Radial],
                    telemetry_hz: 60,
                }
            );
            conn.write_all(&encode_line(&IpcResponse::Ok { id: 1 }).unwrap())
                .unwrap();
            break conn;
        }
        assert!(Instant::now() < limit, "missing reconnect");
        thread::sleep(Duration::from_millis(5));
    };
    let wait = |open: bool| loop {
        let scene = client.latest();
        if (scene.frame.wheel_alpha == 1.0) == open {
            break scene;
        }
        assert!(Instant::now() < limit, "no visibility update");
        thread::sleep(Duration::from_millis(5));
    };
    let mut conn = accept();
    conn.write_all(&encode_line(&radial()).unwrap()).unwrap();
    assert_eq!(wait(true).radial_anchor, ScreenAnchor::BottomRight);
    assert!(client.latest().frame.hud_enabled);
    settings_request(&mut BufReader::new(&conn));
    conn.write_all(DISABLED).unwrap();
    while client.latest().frame.hud_enabled {
        assert!(Instant::now() < limit, "settings not refreshed");
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(client.latest().hud_anchor, ScreenAnchor::BottomRight);
    drop(conn);
    wait(false);
    let mut conn = accept();
    conn.write_all(&encode_line(&radial()).unwrap()).unwrap();
    assert_eq!(wait(true).frame.selected, Some(OutputMode::VirtualDs5));
    conn.write_all(&vec![b' '; MAX_LINE_BYTES]).unwrap();
    wait(false);
    drop(client);
    std::fs::remove_file(path).unwrap();
}
