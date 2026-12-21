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

#[test]
fn notices_are_edge_triggered_not_restarted_by_polling() {
    let mut model = Model::default();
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
    let accept = || loop {
        if let Ok((mut conn, _)) = listener.accept() {
            conn.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            let mut buf = String::new();
            BufReader::new(&conn).read_line(&mut buf).unwrap();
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
    assert_eq!(wait(true).anchor, ScreenAnchor::BottomRight);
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
