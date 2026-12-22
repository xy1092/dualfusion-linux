use OutputMode::*;
use Transport::*;
use dualfusion_core::{
    a2h::AudioToHaptics,
    gyro::GyroMode,
    profiles::{AdaptiveTriggerProfile, LightbarMode},
    radial::RadialTrigger,
    touchpad::TouchpadMode,
    *,
};
use dualfusion_ipc::SliderTarget;
use dualfusion_proto::{AdaptiveTriggerEffect, TouchPoint, buttons::*};

fn frame(buttons: u32) -> RawFrame {
    RawFrame {
        buttons,
        lx: 128,
        ly: 128,
        rx: 128,
        ry: 128,
        ..Default::default()
    }
}
fn profile(mode: OutputMode) -> Profile {
    Profile {
        wired_mode: mode,
        bt_mode: VirtualDs5,
        ..Profile::default()
    }
}
fn ds5(out: &EngineStepOutput<'_>) -> RawFrame {
    let Some(GamepadOutput::VirtualDs5(ds5)) = out.mapped.gamepad else {
        panic!("expected virtual pad")
    };
    ds5.frame
}

#[test]
fn options_chords_capture_once_until_release_without_allocating() {
    for (trigger, partners) in [
        (RadialTrigger::TouchOptions, TOUCH_CLICK),
        (RadialTrigger::L1R1Options, L1 | R1),
    ] {
        let mut engine = FusionEngine::new(Profile {
            radial_trigger: trigger,
            ..profile(VirtualDs5)
        });
        let chord = partners | OPTIONS;
        let allocations = allocation_counter::measure(|| {
            let partial = engine.process_frame(frame(partners), 0, Usb);
            assert!(!partial.radial.open);
            assert_eq!(ds5(&partial).buttons, partners);
            let first = engine.process_frame(frame(chord), 1, Usb);
            assert!(first.radial.open);
            assert!(!first.changes.quick_remap);
            assert_eq!(ds5(&first).buttons, 0);
            engine.set_radial_controls(
                trigger,
                dualfusion_ipc::ScreenAnchor::TopRight,
                SliderTarget::A2hGain,
            );
            assert!(engine.radial_snapshot().open);
            assert_eq!(engine.radial_snapshot().slider_value, 1.0);
            engine.close_radial();
            for bits in [chord, partners] {
                let held = engine.process_frame(frame(bits | CROSS), 2, Usb);
                assert!(!held.radial.open);
                assert_eq!(ds5(&held).buttons, CROSS);
            }
            engine.process_frame(frame(0), 3, Usb);
            assert!(engine.process_frame(frame(chord), 4, Usb).radial.open);
        });
        assert_eq!(allocations.count_total, 0);
    }
}

#[test]
fn pipeline_selects_five_modes_and_remembers_each_transport() {
    let mut e = FusionEngine::new(profile(Direct));
    let input = RawFrame {
        lx: 255,
        ry: 0,
        l2: 100,
        r2: 200,
        gyro: [50, -100, 10],
        touch: [
            TouchPoint {
                active: true,
                id: 4,
                x: 1919,
                y: 1079,
            },
            TouchPoint::default(),
        ],
        ..frame(CROSS | FN_R | UP)
    };
    assert_eq!(
        e.process_frame(input, 0, Usb).mapped,
        MappedOutput::default()
    );
    e.set_mode(Usb, Xbox360);
    let out = e.process_frame(input, 1000, Usb);
    let Some(GamepadOutput::Xbox360(x)) = out.mapped.gamepad else {
        panic!()
    };
    assert_eq!(x.buttons, 0x1001);
    assert_eq!((x.lx, x.ry, x.lt, x.rt), (32767, 32767, 100, 200));
    e.set_mode(Usb, Ds4);
    let out = e.process_frame(input, 2000, Usb);
    let Some(GamepadOutput::Ds4(d)) = out.mapped.gamepad else {
        panic!()
    };
    assert_eq!(d.frame.touch[0].y, 942);
    assert_eq!(d.frame.gyro, input.gyro);
    assert_eq!(d.frame.buttons & FN_R, 0);
    e.set_mode(Usb, Keyboard);
    let out = e.process_frame(input, 3000, Usb);
    assert!(out.mapped.gamepad.is_none());
    assert!(out.mapped.keyboard.key_down(28));
    assert!(out.mapped.keyboard.dy < 0.0);
    let pad = ds5(&e.process_frame(input, 4000, Bluetooth));
    assert_eq!(pad.buttons & FN_R, FN_R);
    assert_eq!(pad.touch, input.touch);
    assert_eq!(e.process_frame(input, 5000, Usb).mode, Keyboard);
    assert_eq!(e.latency.snapshot().intervals, 0);
}

#[test]
fn engine_applies_layer_axes_gyro_rapid_trigger_and_override_precedence() {
    let mut p = profile(VirtualDs5);
    p.button_map.bindings[CROSS.trailing_zeros() as usize].base = Some(SQUARE);
    p.swap_sticks = true;
    p.left_stick.invert_x = true;
    p.gyro.mode = GyroMode::RightStick;
    p.gyro.smoothing_ms = 0.0;
    p.r2_trigger.rapid_trigger = Some(15);
    p.adaptive_triggers = AdaptiveTriggerProfile {
        sync: false,
        left: AdaptiveTriggerEffect::Feedback {
            start_pos: 2,
            force: 3,
        },
        right: AdaptiveTriggerEffect::Off,
    };
    p.lightbar_mode = LightbarMode::CustomRgb(1, 2, 3);
    let mut e = FusionEngine::new(p);
    let mut f = RawFrame {
        rx: 255,
        r2: 100,
        gyro: [0, 500, 0],
        ..frame(CROSS)
    };
    let out = e.process_frame(f, 0, Usb);
    assert_eq!(ds5(&out).buttons, SQUARE | R2);
    assert_eq!(ds5(&out).r2, 255);
    assert_eq!(ds5(&out).lx, 0);
    assert_eq!(out.state.0[10], 5);
    assert_eq!(out.state.0[21..24], [1, 2, 3]);
    assert_eq!(out.state.0[44..], [1, 2, 3]);
    e.global_triggers = Some(AdaptiveTriggerProfile {
        sync: true,
        left: AdaptiveTriggerEffect::Raw([77; 11]),
        right: AdaptiveTriggerEffect::Off,
    });
    f.r2 = 80;
    let out = e.process_frame(f, 1000, Usb);
    assert_eq!(ds5(&out).r2, 0);
    assert_eq!(ds5(&out).rx, 150);
    assert_eq!(out.state.0[10..32], [77; 22]);
}

#[test]
fn remapped_trigger_moves_pressure_without_duplicate_native_axis() {
    let mut p = profile(Xbox360);
    p.button_map.bindings[L2.trailing_zeros() as usize].base = Some(R2);
    p.button_map.bindings[CROSS.trailing_zeros() as usize].base = Some(L2);
    let mut e = FusionEngine::new(p);
    let out = e.process_frame(
        RawFrame {
            l2: 91,
            ..frame(CROSS)
        },
        0,
        Usb,
    );
    let Some(GamepadOutput::Xbox360(x)) = out.mapped.gamepad else {
        panic!()
    };
    assert_eq!((x.lt, x.rt, x.buttons), (255, 91, 0));
}

#[test]
fn mute_tap_hold_radial_selection_and_per_transport_confirmation() {
    let mut e = FusionEngine::new(profile(Direct));
    e.process_frame(frame(0), 0, Usb);
    e.process_frame(frame(MUTE), 1000, Usb);
    let tap = e.process_frame(frame(0), 100_000, Usb);
    assert!(tap.mute_toggled && !tap.radial.open);
    assert_eq!(tap.state.0[8], 1);
    e.process_frame(frame(MUTE), 200_000, Usb);
    assert!(!e.process_frame(frame(MUTE), 619_999, Usb).radial.open);
    let open = e.process_frame(frame(MUTE), 620_000, Usb);
    assert!(open.radial.open && !open.mute_toggled);
    e.process_frame(frame(0), 680_000, Usb);
    e.process_frame(RawFrame { ry: 0, ..frame(0) }, 690_000, Usb);
    let out = e.process_frame(frame(0), 700_000, Usb);
    assert_eq!(out.changes.confirm, Some(Xbox360));
    assert!(!out.radial.open);
    assert_eq!(out.mode, Xbox360);
    assert_eq!(e.profile().bt_mode, VirtualDs5);
    assert!(e.muted());
}

#[test]
fn capture_blocks_wheel_actions_and_analog_triggers_until_full_release() {
    let mut p = profile(VirtualDs5);
    p.radial_trigger = RadialTrigger::PsOptions;
    p.slider_target = SliderTarget::A2hGain;
    let mut e = FusionEngine::new(p);
    assert_eq!(ds5(&e.process_frame(frame(PS), 0, Usb)).buttons, 0);
    assert!(
        e.process_frame(frame(PS | OPTIONS), 50_000, Usb)
            .radial
            .open
    );
    let held = RawFrame {
        l2: 150,
        ly: 0,
        ..frame(PS | OPTIONS | R1 | SQUARE | CROSS)
    };
    let step = e.process_frame(held, 100_000, Usb);
    assert!(step.changes.quick_remap && step.changes.save_foreground && step.changes.toggle_hide);
    assert_eq!(ds5(&step).buttons, 0);
    assert!(e.hide_physical);
    assert!(e.profile().audio_to_haptics.gain > 1.0);
    let close = RawFrame {
        buttons: held.buttons | CIRCLE,
        ..held
    };
    assert!(e.process_frame(close, 120_000, Usb).changes.cancelled);
    let out = e.process_frame(close, 130_000, Usb);
    assert_eq!((ds5(&out).buttons, ds5(&out).l2), (0, 0));
    assert_eq!(ds5(&e.process_frame(frame(PS), 240_000, Usb)).buttons, 0);
    assert_eq!(ds5(&e.process_frame(frame(0), 250_000, Usb)).buttons, 0);
    assert_eq!(
        ds5(&e.process_frame(frame(CIRCLE), 260_000, Usb)).buttons,
        CIRCLE
    );
}

#[test]
fn pause_neutralizes_held_inputs_but_not_latency_and_radial_controls() {
    let mut e = FusionEngine::new(profile(Xbox360));
    e.ops.subscribed = true;
    e.process_frame(frame(CROSS), 0, Usb);
    e.set_paused(true);
    let paused = e.process_frame(frame(CROSS), 1000, Usb);
    assert!(paused.paused);
    assert_eq!(
        paused.mapped.gamepad,
        Some(GamepadOutput::Xbox360(Xbox360Output::default()))
    );
    assert_eq!(e.ops.iter().count(), 1);
    assert_eq!(e.latency.snapshot().stats.hz, 1000);
    e.open_radial(&frame(0), 2000);
    assert!(!e.process_frame(frame(TRIANGLE), 3000, Usb).paused);
    assert!(!e.process_frame(frame(TRIANGLE), 4000, Usb).paused);
    e.close_radial();
    e.set_mode(Usb, Direct);
    let count = e.ops.iter().count();
    e.process_frame(frame(CROSS), 5000, Usb);
    assert_eq!(e.ops.iter().count(), count);
}

#[test]
fn touch_mouse_suppresses_game_contacts_and_inertia_stops_on_profile_or_wheel() {
    let mut p = profile(VirtualDs5);
    p.touchpad.mode = TouchpadMode::Mouse;
    let mut e = FusionEngine::new(p.clone());
    for switch in [false, true] {
        let t = if switch { 100_000 } else { 0 };
        let mut f = frame(0);
        f.touch[0] = TouchPoint {
            active: true,
            id: 5,
            x: 300,
            y: 100,
        };
        e.process_frame(f, t, Usb);
        f.touch[0].x += 100;
        let move_step = e.process_frame(f, t + 10_000, Usb);
        assert_eq!(move_step.mapped.keyboard.dx, 100.0);
        assert!(!ds5(&move_step).touch[0].active);
        assert!(
            e.process_frame(frame(0), t + 20_000, Usb)
                .mapped
                .keyboard
                .dx
                > 0.0
        );
        if switch {
            e.set_profile(p.clone());
        } else {
            e.open_radial(&frame(0), t + 25_000);
            e.close_radial();
        }
        assert_eq!(
            e.process_frame(frame(0), t + 30_000, Usb)
                .mapped
                .keyboard
                .dx,
            0.0
        );
    }
}

#[test]
fn wheel_consumes_mute_even_when_released_after_close() {
    let mut e = FusionEngine::new(profile(VirtualDs5));
    e.open_radial(&frame(0), 0);
    assert!(e.process_frame(frame(MUTE), 1000, Usb).radial.open);
    e.process_frame(frame(MUTE | CIRCLE), 2000, Usb);
    e.process_frame(frame(MUTE), 3000, Usb);
    assert!(!e.process_frame(frame(0), 4000, Usb).mute_toggled);
    assert!(!e.muted());
}

#[test]
fn hot_paths_do_not_allocate_even_with_logging_and_menu_transitions() {
    use std::hint::black_box;
    let mut p = profile(Direct);
    p.gyro.mode = GyroMode::FlickStick;
    p.touchpad.mode = TouchpadMode::Mouse;
    p.audio_to_haptics.enabled = true;
    let mut dsp = AudioToHaptics::new(&p.audio_to_haptics);
    let mut e = FusionEngine::new(p);
    e.ops.subscribed = true;
    let mut samples = [[0; 2]; 512];
    let info = allocation_counter::measure(|| {
        let mut t = 0;
        for mode in [Direct, Xbox360, Ds4, Keyboard, VirtualDs5] {
            e.set_mode(Usb, mode);
            for i in 0..=u8::MAX {
                let mut raw = frame(CROSS | R1);
                raw.rx = i;
                raw.touch[0] = TouchPoint {
                    active: true,
                    id: 2,
                    x: u16::from(i),
                    y: 50,
                };
                if i == 128 {
                    e.open_radial(&raw, t);
                }
                if i == 140 {
                    raw.buttons |= CIRCLE;
                }
                black_box(e.process_frame(raw, t, Usb));
                t += 1000;
            }
        }
        black_box(e.latency.snapshot());
        dsp.process(black_box(&[[12000, -3000]; 512]), &mut samples);
        black_box(&samples);
    });
    assert_eq!(info.count_total, 0);
    assert_eq!(info.bytes_total, 0);
}

#[test]
fn hybrid_layers_chord_priority_latching_and_direct_shortcuts() {
    use mapping::{ChordBinding, KeyAction::*, MouseButton};
    let mut p = profile(VirtualDs5);
    p.button_map.modifier = FN_L;
    let b = &mut p.button_map.bindings[5];
    b.hybrid_key = Some(Key {
        key: 30,
        modifiers: 15,
    });
    b.combo_hybrid = Some(Mouse(MouseButton::Right));
    b.hold_hybrid = Some(Key {
        key: 31,
        modifiers: 0,
    });
    p.chords = vec![
        ChordBinding {
            key_a: 5,
            key_b: 6,
            target_button: R2,
            target_key: None,
        },
        ChordBinding {
            key_a: 6,
            key_b: 7,
            target_button: 0,
            target_key: Some(Key {
                key: 32,
                modifiers: 0,
            }),
        },
    ];
    let mut e = FusionEngine::new(p);
    let info = allocation_counter::measure(|| {
        let out = e.process_frame(frame(CROSS | CIRCLE | TRIANGLE), 0, Usb);
        assert_eq!(ds5(&out).buttons, R2 | TRIANGLE);
        assert_eq!(ds5(&out).r2, 255);
        assert!(!out.mapped.keyboard.key_down(32));
        assert_eq!(ds5(&e.process_frame(frame(CIRCLE), 1000, Usb)).buttons, 0);
        e.process_frame(frame(0), 2000, Usb);
        e.set_mode(Usb, Direct);
        assert!(
            e.process_frame(frame(CIRCLE | TRIANGLE), 3000, Usb)
                .mapped
                .keyboard
                .key_down(32)
        );
        e.process_frame(frame(CROSS), 4000, Usb);
        let keys = e.process_frame(frame(0), 5000, Usb).mapped.keyboard;
        for code in [29, 42, 56, 125, 30] {
            assert!(keys.key_down(code));
        }
        e.process_frame(frame(FN_L | CROSS), 6000, Usb);
        assert_eq!(
            e.process_frame(frame(0), 7000, Usb)
                .mapped
                .keyboard
                .mouse_buttons,
            2
        );
        e.process_frame(frame(CROSS), 8000, Usb);
        assert!(
            e.process_frame(frame(CROSS), 408000, Usb)
                .mapped
                .keyboard
                .key_down(31)
        );
    });
    assert_eq!(info.count_total, 0);
}

#[test]
fn split_touch_swipe_pulses_guide_and_mute_ownership() {
    use mapping::{KeyAction, SwipeAction};
    let mut p = profile(VirtualDs5);
    p.radial_trigger = RadialTrigger::Disabled;
    p.guide_method = profiles::GuideMethod::Disabled;
    p.button_map.bindings[18].base = Some(CROSS);
    p.button_map.bindings[24].base = Some(L1);
    p.button_map.bindings[25].base = Some(R1);
    p.touchpad.touch_split_click = true;
    p.touchpad.swipe_targets = [
        SwipeAction::Button(UP),
        SwipeAction::Button(DOWN),
        SwipeAction::Button(LEFT),
        SwipeAction::Key(KeyAction::Key {
            key: 30,
            modifiers: 1,
        }),
    ];
    let mut e = FusionEngine::new(p);
    let mut f = frame(TOUCH_CLICK | MUTE | PS);
    f.touch[1] = TouchPoint {
        active: true,
        x: 959,
        y: 500,
        ..Default::default()
    };
    let out = e.process_frame(f, 0, Usb);
    assert!(!out.mute_toggled);
    assert_eq!(ds5(&out).buttons, L1 | CROSS);
    f.touch[1].x = 960;
    f.buttons = TOUCH_CLICK;
    assert_eq!(ds5(&e.process_frame(f, 1, Usb)).buttons, R1);
    for (i, (x, y, mask)) in [
        (960, 200, UP),
        (960, 800, DOWN),
        (600, 500, LEFT),
        (1300, 500, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let t = 100000 * (i as u64 + 1);
        e.process_frame(frame(0), t, Usb);
        f.buttons = 0;
        f.touch[1].x = 960;
        f.touch[1].y = 500;
        e.process_frame(f, t + 1, Usb);
        f.touch[1].x = x;
        f.touch[1].y = y;
        let out = e.process_frame(f, t + 2, Usb);
        assert_eq!(ds5(&out).buttons, mask);
        assert_eq!(out.mapped.keyboard.key_down(30), mask == 0);
        let out = e.process_frame(f, t + 45002, Usb);
        assert_eq!(ds5(&out).buttons, 0);
        assert!(!out.mapped.keyboard.key_down(30));
    }
}

#[test]
fn gyro_modes_rate_and_live_updates_preserve_input_state() {
    use gyro::{Activation, GyroTriggerMode};
    let mut p = profile(VirtualDs5);
    p.gyro.activation = Activation::ToggleMute;
    p.gyro.mode = GyroMode::RightStick;
    p.gyro.smoothing_ms = 0.0;
    p.radial_trigger = RadialTrigger::Disabled;
    let mut e = FusionEngine::new(p.clone());
    let mut f = frame(MUTE);
    f.gyro[1] = 1000;
    let out = e.process_frame(f, 1000, Usb);
    assert!(!out.mute_toggled);
    let first = ds5(&out).rx;
    assert!(first > 128);
    let mut params = p.live_params();
    params.rumble_percent = 30;
    e.set_live_params(params);
    f.buttons = 0;
    assert_eq!(ds5(&e.process_frame(f, 2000, Usb)).rx, first);
    assert_eq!(ds5(&e.process_frame(f, 6000, Usb)).rx, first);
    p.gyro.activation = Activation::HoldTouchRight;
    p.gyro.trigger_mode = GyroTriggerMode::Suppress;
    e.set_profile(p);
    f.touch[1] = TouchPoint {
        active: true,
        x: 960,
        ..Default::default()
    };
    assert_eq!(ds5(&e.process_frame(f, 7000, Usb)).rx, 128);
    f.touch[1].x = 959;
    assert_eq!(ds5(&e.process_frame(f, 8000, Usb)).rx, first);
    e.set_paused(true);
    assert!(!e.process_frame(frame(MUTE), 9000, Usb).mute_toggled);
    e.set_paused(false);
    e.open_radial(&frame(0), 10000);
    e.set_live_params(params);
    assert!(e.radial_snapshot().open);
}

#[test]
fn trigger_hold_and_chords_require_half_travel_without_quantizing_normal_pressure() {
    use mapping::{ChordBinding, KeyAction};
    for (source, other) in [(L2, R2), (R2, L2)] {
        let trigger = |pressure, buttons| RawFrame {
            l2: if source == L2 { pressure } else { 0 },
            r2: if source == R2 { pressure } else { 0 },
            ..frame(buttons)
        };
        let mut p = profile(VirtualDs5);
        let index = source.trailing_zeros() as usize;
        p.button_map.bindings[index].hybrid_key = Some(KeyAction::Key {
            key: 30,
            modifiers: 0,
        });
        p.button_map.bindings[index].hold = Some(SQUARE);
        let mut e = FusionEngine::new(p.clone());
        for (t, pressure) in [(0, 1), (1000, 0), (2000, 127), (500_000, 127), (501_000, 0)] {
            let out = e.process_frame(trigger(pressure, 0), t, Usb);
            assert!(!out.mapped.keyboard.key_down(30));
            assert_eq!(ds5(&out).buttons, 0);
        }
        e.process_frame(trigger(128, 0), 502_000, Usb);
        assert!(
            e.process_frame(trigger(127, 0), 503_000, Usb)
                .mapped
                .keyboard
                .key_down(30)
        );
        assert!(
            !e.process_frame(trigger(0, 0), 548_000, Usb)
                .mapped
                .keyboard
                .key_down(30)
        );
        p.button_map.bindings[index] = mapping::ButtonBinding {
            base: Some(other),
            ..Default::default()
        };
        p.chords.push(ChordBinding {
            key_a: index as u8,
            key_b: CROSS.trailing_zeros() as u8,
            target_button: TRIANGLE,
            target_key: None,
        });
        e.set_profile(p);
        for (i, pressure) in [1, 127, 128, 127].into_iter().enumerate() {
            let pad =
                ds5(&e.process_frame(trigger(pressure, CROSS), 600_000 + i as u64 * 1000, Usb));
            let axis = if other == R2 { pad.r2 } else { pad.l2 };
            if pressure == 128 {
                assert_eq!((pad.buttons, axis), (TRIANGLE, 0));
            } else {
                assert_eq!(axis, pressure);
                assert_eq!(pad.buttons, if i == 3 { other } else { other | CROSS });
            }
        }
    }
}
