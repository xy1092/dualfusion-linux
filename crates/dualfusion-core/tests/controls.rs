use dualfusion_core::{OutputMode, RawFrame, Transport, axes::*, gyro::*, mapping::*, profiles::*};
use dualfusion_proto::{AdaptiveTriggerEffect, buttons::*};
use std::{fs, path::Path};

fn near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-4, "{actual} vs {expected}");
}

#[test]
fn settings_fill_defaults_and_recover_atomic_backup() {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("settings-{}", std::process::id()));
    let settings: AppSettings = serde_json::from_str(r#"{"language":"en"}"#).unwrap();
    assert_eq!(
        settings,
        AppSettings {
            language: AppLanguage::En,
            ..Default::default()
        }
    );
    settings.save(&dir).unwrap();
    assert_eq!(AppSettings::load(&dir).unwrap(), settings);
    AppSettings::default().save(&dir).unwrap();
    assert!(!dir.join("settings.json.tmp").exists());
    fs::write(dir.join("settings.json"), b"{truncated").unwrap();
    assert_eq!(AppSettings::load(&dir).unwrap(), settings);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn profile_atomic_roundtrip_backup_and_invalid_store_recovery() {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("profiles-{}", std::process::id()));
    let mut store = ProfileStore::default();
    let profile = &mut store.profiles[0];
    profile.adaptive_triggers.left = AdaptiveTriggerEffect::MultiVibration {
        amplitudes: [3; 10],
        frequency_hz: 99,
    };
    profile.adaptive_triggers.right = AdaptiveTriggerEffect::Raw([7; 11]);
    profile.button_map.bindings[1].combo = Some(PS);
    profile.left_stick.curve = Curve::Custom(1.7);
    store.save(&dir).unwrap();
    assert_eq!(ProfileStore::load(&dir).unwrap(), store);
    let previous = store.clone();
    store.profiles[0].name = "游戏🎮".into();
    store.save(&dir).unwrap();
    assert!(!dir.join("profiles.json.tmp").exists());
    let primary = dir.join("profiles.json");
    let backup = dir.join("profiles.json.bak");
    assert_eq!(
        serde_json::from_slice::<ProfileStore>(&fs::read(&backup).unwrap()).unwrap(),
        previous
    );
    assert_eq!(ProfileStore::load(&dir).unwrap(), store);
    fs::write(&primary, b"{truncated").unwrap();
    assert_eq!(ProfileStore::load(&dir).unwrap(), previous);
    store.save(&dir).unwrap();
    assert_eq!(ProfileStore::load(&dir).unwrap(), store);
    let mut invalid = store.clone();
    invalid.profiles[0].audio_to_haptics.stereo_separation = Some(f32::NAN);
    assert!(invalid.save(&dir).is_err());
    assert!(!dir.join("profiles.json.tmp").exists());
    invalid = store.clone();
    invalid.profiles[0].speaker_volume = 101;
    assert!(invalid.save(&dir).is_err());
    assert_eq!(ProfileStore::load(&dir).unwrap(), store);
    invalid.profiles.push(store.profiles[0].clone());
    assert!(invalid.save(&dir).is_err());
    fs::remove_file(primary).unwrap();
    fs::remove_file(backup).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn deterministic_foreground_resident_global_priority_and_transport_memory() {
    let mut store = ProfileStore::default();
    let resident = Profile {
        id: "resident".into(),
        is_global: false,
        process_names: vec!["code".into()],
        ..Profile::default()
    };
    let fg = Profile {
        id: "fg".into(),
        is_global: false,
        foreground_only: true,
        steam_app_ids: vec![42],
        niri_app_ids: vec!["game".into()],
        ..Profile::default()
    };
    store.profiles.extend([resident, fg]);
    let app = AppIdentity {
        steam_app_id: Some(42),
        ..Default::default()
    };
    let game = AppIdentity {
        niri_app_id: Some("game"),
        ..Default::default()
    };
    let code = AppIdentity {
        process_name: Some("code"),
        ..Default::default()
    };
    for active in [app, game] {
        assert_eq!(store.resolve(Some(&active), &[code]).unwrap().id, "fg");
        assert_eq!(store.resolve(None, &[active]).unwrap().id, "global");
    }
    assert_eq!(store.resolve(None, &[app, code]).unwrap().id, "resident");
    let profile = &mut store.profiles[0];
    profile.set_mode(Transport::Usb, OutputMode::Ds4);
    profile.set_mode(Transport::Bluetooth, OutputMode::Keyboard);
    assert_eq!(profile.mode(Transport::Usb), OutputMode::Ds4);
    assert_eq!(profile.mode(Transport::Bluetooth), OutputMode::Keyboard);
}

#[test]
fn circular_deadzone_outer_saturation_anti_deadzone_and_inversion() {
    let mut c = StickConfig {
        deadzone: 0.2,
        outer_deadzone: 0.2,
        ..Default::default()
    };
    assert_eq!(c.apply([0.12, 0.12]), [0.0; 2]);
    near(c.apply([0.5, 0.0])[0], 0.5);
    near(c.apply([0.8, 0.0])[0], 1.0);
    c.invert_y = true;
    c.invert_x = true;
    let [x, y] = c.apply([1.0, 1.0]);
    near(x, -std::f32::consts::FRAC_1_SQRT_2);
    near(x, y);
    c.anti_deadzone = 0.2;
    assert!(c.apply([0.200001, 0.0])[0].abs() < 0.001);
    near(c.apply([0.5, 0.0])[0], -0.6);
    for b in 0..=255 {
        assert_eq!(to_bytes(normalize(b, 255 - b)), [b, 255 - b]);
    }
}

#[test]
fn curve_presets_and_custom_exponents_are_monotone() {
    for curve in [
        Curve::Linear,
        Curve::Precision,
        Curve::Aggressive,
        Curve::Dynamic,
        Curve::Custom(1.8),
    ] {
        let c = StickConfig {
            curve,
            deadzone: 0.0,
            ..Default::default()
        };
        let mut last = 0.0;
        for i in 0..=100 {
            let v = c.apply([i as f32 / 100.0, 0.0])[0];
            assert!(v >= last);
            last = v;
        }
        near(last, 1.0);
    }
}

#[test]
fn analog_hair_and_rapid_trigger_track_peak_and_trough() {
    let mut state = TriggerState::default();
    let mut c = TriggerConfig {
        deadzone: 55,
        ..Default::default()
    };
    assert_eq!(
        [54, 55, 155, 255].map(|v| state.apply(c, v)),
        [0, 0, 127, 255]
    );
    c.deadzone = 0;
    c.hair_trigger = Some(10);
    assert_eq!([9, 10, 11].map(|v| state.apply(c, v)), [0, 255, 255]);
    c.rapid_trigger = Some(20);
    assert_eq!(
        [10, 20, 200, 181, 180, 100, 119, 120, 0].map(|v| state.apply(c, v)),
        [0, 255, 255, 255, 0, 0, 0, 255, 0]
    );
}

#[test]
fn button_layers_latch_and_hold_does_not_leak_short_press() {
    let mut map = ButtonMap {
        modifier: FN_L,
        hold_threshold_ms: 200,
        ..Default::default()
    };
    map.bindings[CROSS.trailing_zeros() as usize] = ButtonBinding {
        base: Some(CIRCLE),
        combo: Some(OPTIONS),
        hold: Some(TRIANGLE),
        ..Default::default()
    };
    let mut input = ButtonMapper::default();
    assert_eq!(input.update(&map, FN_L | CROSS, 0), 0);
    assert_eq!(input.update(&map, CROSS, 50_000), 0);
    assert_eq!(input.update(&map, 0, 100_000), OPTIONS);
    assert_eq!(input.update(&map, CROSS, 200_000), 0);
    assert_eq!(input.update(&map, CROSS, 399_999), 0);
    assert_eq!(input.update(&map, CROSS, 400_000), TRIANGLE);
    assert_eq!(input.update(&map, 0, 400_001), 0);
    assert_eq!(input.update(&map, CROSS, 500_000), 0);
    assert_eq!(input.update(&map, 0, 600_000), CIRCLE);
    assert_eq!(input.update(&map, 0, 644_999), CIRCLE);
    assert_eq!(input.update(&map, 0, 645_000), 0);
}

#[test]
fn turbo_uses_time_not_report_counts() {
    let mut map = ButtonMap::default();
    map.bindings[SQUARE.trailing_zeros() as usize].turbo_hz = 10;
    let mut input = ButtonMapper::default();
    for (time, expected) in [
        (0, SQUARE),
        (49_999, SQUARE),
        (50_000, 0),
        (99_999, 0),
        (100_000, SQUARE),
        (1_000_000, SQUARE),
    ] {
        assert_eq!(input.update(&map, SQUARE | LEFT, time), expected | LEFT);
    }
}

#[test]
fn desktop_keys_pointer_scroll_and_stick_rim() {
    let mut mapper = KeyboardMapper::default();
    let mut config = KeyboardConfig::desktop_default();
    let mut out = KeyboardMouseDelta::default();
    mapper.apply(
        &config,
        CROSS | L2,
        [[0.7, -0.7], [1.0, -0.5]],
        0.01,
        &mut out,
    );
    assert!(out.key_down(17) && out.key_down(32) && out.key_down(28));
    assert!(!out.key_down(1000));
    assert_eq!(out.mouse_buttons, MouseButton::Right as u8);
    near(out.dx, 12.0);
    near(out.dy, -6.0);
    config.left = StickMode::Scroll;
    config.right = StickMode::Arrows;
    out = KeyboardMouseDelta::default();
    mapper.apply(&config, 0, [[-1.0, 1.0], [0.0, -1.0]], 0.1, &mut out);
    assert!(out.key_down(103));
    near(out.wheel_y, -96.0);
    near(out.wheel_x, -96.0);
    config.left = StickMode::Off;
    config.right = StickMode::DialScroll;
    out = KeyboardMouseDelta::default();
    for stick in [[1.0, 0.0], [0.0, 1.0]] {
        mapper.apply(&config, 0, [[0.0; 2], stick], 0.01, &mut out);
    }
    near(out.wheel_y, -360.0);
}

#[test]
fn flick_snaps_ninety_and_one_eighty_then_tracks_wrapped_rim() {
    let mut f = FlickStick::default();
    near(f.update([0.8, 0.0], 0, 100), 0.0);
    near(f.update([1.0, 0.0], 1_000, 100), 0.0);
    near(f.update([1.0, 0.0], 51_000, 100), 45.0);
    near(f.update([1.0, 0.0], 101_000, 100), 45.0);
    near(f.update([0.0, 1.0], 102_000, 100), 90.0);
    near(f.update([-1.0, 0.0], 103_000, 100), 90.0);
    near(f.update([0.0; 2], 104_000, 100), 0.0);
    near(f.update([0.0, 1.0], 105_000, 100), 0.0);
    near(f.update([0.0; 2], 205_000, 100), 180.0);
    near(f.update([-1.0, 0.0], 206_000, 0), -90.0);
}

#[test]
fn stationary_bias_gating_smoothing_and_delta_time() {
    let mut cal = GyroCalibration::default();
    assert_eq!(cal.bias(), None);
    cal.push([9, -21, 1]);
    cal.push([11, -19, 3]);
    let bias = cal.bias().unwrap();
    assert_eq!(bias, [10.0, -20.0, 2.0]);
    let mut c = GyroConfig {
        mode: GyroMode::Mouse,
        bias,
        smoothing_ms: 0.0,
        ..Default::default()
    };
    let mut state = GyroState::default();
    let mut frame = RawFrame {
        gyro: [10, -20, 2],
        ..Default::default()
    };
    let update = |s: &mut GyroState, c: &GyroConfig, f: &RawFrame, tap, dt| {
        s.update(c, f, [0.0; 2], tap, 0, dt)
    };
    assert_eq!(update(&mut state, &c, &frame, false, 0.01).mouse, [0.0; 2]);
    frame.gyro = [110, 180, 2];
    c.activation = Activation::HoldL2;
    assert_eq!(update(&mut state, &c, &frame, false, 0.01).mouse, [0.0; 2]);
    frame.l2 = 1;
    assert_eq!(
        update(&mut state, &c, &frame, false, 0.01).mouse,
        [2.0, 1.0]
    );
    c.mode = GyroMode::RightStick;
    c.activation = Activation::ToggleMute;
    assert_eq!(
        update(&mut state, &c, &frame, true, 0.005).stick,
        [200.0 / (16.4 * 180.0), 100.0 / (16.4 * 180.0)]
    );
    assert_eq!(update(&mut state, &c, &frame, true, 0.005).stick, [0.0; 2]);
    c.smoothing_ms = 10.0;
    c.deadzone = 100.0;
    c.activation = Activation::HoldTouch;
    frame.buttons = TOUCH_CLICK;
    let [x, y] = update(&mut state, &c, &frame, false, 0.01).stick;
    near(x, (1.0 - (-1.0_f32).exp()) * 100.0 / (16.4 * 180.0));
    near(y, 0.0);
    c.mode = GyroMode::FlickStick;
    c.activation = Activation::HoldR2;
    c.flick_time_ms = 0;
    frame.r2 = 1;
    let motion = state.update(&c, &frame, [1.0, 0.0], false, 1000, 0.01);
    assert!(motion.mouse[0] > 90.0);
}

#[test]
fn legacy_binding_arrays_and_shared_store_validation() {
    let mut document = serde_json::to_value(Profile::default()).unwrap();
    for name in ["button_map", "keyboard_preset"] {
        document[name]["bindings"]
            .as_array_mut()
            .unwrap()
            .truncate(24);
    }
    let p: Profile = serde_json::from_value(document).unwrap();
    assert_eq!(p.button_map.bindings[25], ButtonBinding::default());
    assert_eq!(p.keyboard_preset.bindings[24], None);
    let mut store = ProfileStore { profiles: vec![p] };
    store.validate().unwrap();
    for key in [0, 0x130, 0x221, 0x2c0, 999] {
        store.profiles[0].keyboard_preset.bindings[0] = Some(KeyBinding::Key(key));
        assert!(store.validate().is_err());
    }
    store.profiles[0].keyboard_preset.bindings[0] = None;
    store.profiles[0].chords = vec![
        ChordBinding {
            key_a: 1,
            key_b: 2,
            target_button: CROSS,
            target_key: None
        };
        6
    ];
    store.validate().unwrap();
    let extra = store.profiles[0].chords[0];
    store.profiles[0].chords.push(extra);
    assert!(store.validate().is_err());
    store.profiles[0].chords.clear();
    store.profiles[0].audio_to_haptics.lowpass_hz = 301;
    assert!(store.validate().is_err());
}
