use dualfusion_core::{
    OutputMode, RawFrame,
    mapping::{Gesture, MouseButton},
    radial::*,
    touchpad::*,
};
use dualfusion_ipc::{RadialSector, ScreenAnchor, SliderTarget};
use dualfusion_proto::{TouchPoint, buttons::*};

fn point(id: u8, x: u16, y: u16) -> TouchPoint {
    TouchPoint {
        id,
        x,
        y,
        active: true,
    }
}
fn single(x: u16, y: u16) -> [TouchPoint; 2] {
    [point(1, x, y), TouchPoint::default()]
}
fn mouse() -> TouchpadConfig {
    TouchpadConfig {
        mode: TouchpadMode::Mouse,
        ..Default::default()
    }
}

#[test]
fn contact_continuity_inertia_decay_retouch_and_reset() {
    let mut pad = Touchpad::default();
    let cfg = TouchpadConfig {
        sensitivity_percent: 150,
        ..mouse()
    };
    let none = [TouchPoint::default(); 2];
    pad.update(&cfg, single(100, 200), false, 0);
    let motion = pad.update(&cfg, [none[0], point(1, 150, 180)], false, 10_000);
    assert_eq!((motion.dx, motion.dy), (75.0, -30.0));
    let coast = pad.update(&cfg, none, false, 20_000);
    let later = pad.update(&cfg, none, false, 30_000);
    assert!(coast.dx > later.dx && later.dx > 0.0 && coast.dy < 0.0);
    assert_eq!(pad.update(&cfg, single(1600, 400), false, 40_000).dx, 0.0);
    assert_eq!(
        pad.update(&cfg, [point(2, 300, 50), none[0]], false, 50_000)
            .dx,
        0.0
    );
    assert_eq!(pad.update(&cfg, none, false, 60_000).mouse_buttons, 0);
    pad.reset();
    assert_eq!(pad.update(&cfg, none, false, 70_000), Default::default());
}

#[test]
fn press_latches_zone_and_locks_motion_for_45ms() {
    let mut pad = Touchpad::default();
    let cfg = mouse();
    let pressed = pad.update(&cfg, single(1400, 500), true, 1_000);
    assert_eq!(pressed.mouse_buttons, MouseButton::Right as u8);
    let drag = pad.update(&cfg, single(600, 500), true, 2_000);
    assert_eq!(drag.mouse_buttons, MouseButton::Right as u8);
    assert_eq!(drag.dx, 0.0);
    assert_eq!(pad.update(&cfg, single(610, 500), true, 45_999).dx, 0.0);
    let drag = pad.update(&cfg, single(620, 500), true, 46_000);
    assert_eq!(
        (drag.dx, drag.mouse_buttons),
        (10.0, MouseButton::Right as u8)
    );
    pad.update(&cfg, single(620, 500), false, 47_000);
    assert_eq!(
        pad.update(&cfg, single(300, 0), true, 48_000).mouse_buttons,
        MouseButton::Left as u8
    );
    assert_eq!(
        pad.update(&cfg, Default::default(), false, 49_000),
        Default::default()
    );
    assert_eq!(
        pad.update(&cfg, Default::default(), false, 100_000),
        Default::default()
    );
}

#[test]
fn tap_vs_two_finger_tap_and_non_tap() {
    let mut pad = Touchpad::default();
    let cfg = mouse();
    let p = single(100, 200);
    let two = [p[0], point(2, 200, 300)];
    pad.update(&cfg, p, false, 0);
    let lift = pad.update(&cfg, Default::default(), false, 90_000);
    assert_eq!(lift.mouse_buttons, MouseButton::Left as u8);
    pad.update(&cfg, p, false, 100_000);
    pad.update(&cfg, two, false, 120_000);
    pad.update(&cfg, p, false, 150_000);
    let lift = pad.update(&cfg, Default::default(), false, 180_000);
    assert_eq!(lift.mouse_buttons, MouseButton::Right as u8);
    pad.update(&cfg, p, false, 200_000);
    assert_eq!(
        pad.update(&cfg, Default::default(), false, 500_000)
            .mouse_buttons,
        0
    );
    pad.update(&cfg, p, false, 600_000);
    pad.update(&cfg, single(140, 200), false, 610_000);
    assert_eq!(
        pad.update(&cfg, Default::default(), false, 620_000)
            .mouse_buttons,
        0
    );
}

#[test]
fn touchdown_rollover_spike_and_edge_guard_prevent_drift() {
    let mut pad = Touchpad::default();
    let cfg = mouse();
    let none = [TouchPoint::default(); 2];

    // 1. Fingertip -> finger-pad rollover within 26 units emits zero cursor drift or inertia.
    pad.update(&cfg, single(500, 500), false, 0);
    for (i, (x, y)) in [(506, 504), (514, 510), (520, 512)].into_iter().enumerate() {
        let out = pad.update(&cfg, single(x, y), false, (i as u64 + 1) * 4_000);
        assert_eq!((out.dx, out.dy), (0.0, 0.0));
    }
    let lift = pad.update(&cfg, none, false, 20_000);
    assert_eq!((lift.dx, lift.dy), (0.0, 0.0));

    // 2. Deliberate breakout past 26 units moves cleanly without dumping the anchor offset,
    //    and a sudden single-frame capacitive snap (>180u in <=8ms) is rejected.
    pad.update(&cfg, single(500, 500), false, 30_000);
    assert_eq!(pad.update(&cfg, single(520, 500), false, 34_000).dx, 0.0);
    let breakout = pad.update(&cfg, single(532, 500), false, 38_000);
    assert_eq!(breakout.dx, 12.0);
    let spike = pad.update(&cfg, single(760, 500), false, 42_000);
    assert_eq!((spike.dx, spike.dy), (0.0, 0.0));
    let coast_after_spike = pad.update(&cfg, none, false, 46_000);
    assert_eq!((coast_after_spike.dx, coast_after_spike.dy), (0.0, 0.0));

    // 3. Accidental outer bezel graze is ignored until lifted.
    pad.update(&cfg, single(20, 500), false, 50_000);
    assert_eq!(pad.update(&cfg, single(80, 500), false, 54_000).dx, 0.0);
    assert_eq!(pad.update(&cfg, none, false, 60_000).mouse_buttons, 0);
}

#[test]
fn centroid_scroll_slot_swap_and_one_shot_gesture() {
    let mut pad = Touchpad::default();
    let cfg = TouchpadConfig {
        gestures: true,
        ..mouse()
    };
    pad.update(&cfg, [point(1, 100, 200), point(2, 200, 200)], false, 0);
    let out = pad.update(&cfg, [point(2, 210, 190), point(1, 120, 194)], false, 1_000);
    assert_eq!(
        (out.wheel_x, out.wheel_y, out.dx, out.dy),
        (15.0, 8.0, 0.0, 0.0)
    );
    let next = [point(1, 500, 190), point(2, 600, 190)];
    assert_eq!(
        pad.update(&cfg, next, false, 2_000).gesture,
        Some(Gesture::SwipeRight)
    );
    assert_eq!(pad.update(&cfg, next, false, 3_000).gesture, None);
    assert_eq!(
        pad.update(&cfg, Default::default(), false, 4_000)
            .mouse_buttons,
        0
    );
}

#[test]
fn dial_directions_regions_and_initial_lock() {
    for (dial_region, cx) in [
        (DialRegion::Full, 960),
        (DialRegion::Left, 480),
        (DialRegion::Right, 1440),
    ] {
        let mut pad = Touchpad::default();
        let cfg = TouchpadConfig {
            mode: TouchpadMode::DialScroll,
            dial_region,
            ..mouse()
        };
        let east = single(cx + 200, 540);
        let south = single(cx, 740);
        assert_eq!(pad.update(&cfg, east, false, 0).wheel_y, 0.0);
        assert!(pad.update(&cfg, south, false, 1_000).wheel_y < 0.0);
        assert!(pad.update(&cfg, east, false, 2_000).wheel_y > 0.0);
        assert_eq!(pad.update(&cfg, single(cx, 540), false, 3_000).wheel_y, 0.0);
        assert_eq!(pad.update(&cfg, south, false, 4_000).wheel_y, 0.0);
    }
    let cfg = TouchpadConfig {
        mode: TouchpadMode::DialScroll,
        dial_region: DialRegion::Left,
        ..mouse()
    };
    let mut pad = Touchpad::default();
    pad.update(&cfg, single(970, 540), false, 0);
    let out = pad.update(&cfg, single(930, 600), false, 10_000);
    assert_eq!(out.wheel_y, 0.0);
    assert_eq!(out.dx, -40.0);
}

#[test]
fn ps_reserve_and_clean_replay_boundaries() {
    let mut g = PsChordGuard::default();
    let t = RadialTrigger::PsOptions;
    assert_eq!(g.filter(PS | CROSS, t, 0).buttons, CROSS);
    assert_eq!(g.filter(PS, t, 89_999).buttons, 0);
    assert_eq!(g.filter(PS, t, 90_000).buttons, PS);
    assert_eq!(g.filter(0, t, 91_000).buttons, 0);
    assert_eq!(g.filter(PS, t, 100_000).buttons, 0);
    assert_eq!(g.filter(0, t, 120_000).buttons, PS);
    assert_eq!(g.filter(0, t, 139_999).buttons, PS);
    assert_eq!(g.filter(0, t, 140_000).buttons, 0);
    assert_eq!(g.filter(PS, RadialTrigger::MuteHold, 150_000).buttons, PS);
}

#[test]
fn consumed_chords_and_closing_buttons_do_not_leak_on_release() {
    for (t, partner) in [
        (RadialTrigger::PsCreate, CREATE),
        (RadialTrigger::PsOptions, OPTIONS),
    ] {
        let mut g = PsChordGuard::default();
        assert_eq!(g.filter(PS, t, 0).buttons, 0);
        assert_eq!(
            g.filter(PS | partner, t, 80_000),
            Guarded {
                buttons: 0,
                open: true
            }
        );
        g.suppress_until_release(CIRCLE | TOUCH_CLICK);
        assert_eq!(
            g.filter(PS | partner | CIRCLE | TOUCH_CLICK | L1, t, 100_000),
            Guarded {
                open: false,
                buttons: L1
            }
        );
        assert_eq!(g.filter(PS | CIRCLE, t, 200_000).buttons, 0);
        assert_eq!(g.filter(0, t, 210_000).buttons, 0);
        assert_eq!(g.filter(CIRCLE, t, 211_000).buttons, CIRCLE);
    }
}

#[test]
fn mute_short_dead_band_hold_and_immediate_press() {
    let mut m = MuteTapDetector::default();
    let t = RadialTrigger::MuteHold;
    for (start, duration, expected) in [
        (0, 359_999, MuteEvent::Tap),
        (500_000, 360_000, MuteEvent::None),
        (1_000_000, 419_999, MuteEvent::None),
    ] {
        assert_eq!(m.update(true, t, start), MuteEvent::None);
        assert_eq!(m.update(false, t, start + duration), expected);
    }
    assert_eq!(m.update(true, t, 2_000_000), MuteEvent::None);
    assert_eq!(m.update(true, t, 2_420_000), MuteEvent::Open);
    assert_eq!(m.update(true, t, 2_500_000), MuteEvent::None);
    assert_eq!(m.update(false, t, 2_600_000), MuteEvent::None);
    assert_eq!(
        m.update(true, RadialTrigger::PsCreate, 3_000_000),
        MuteEvent::Tap
    );
    assert_eq!(
        m.update(true, RadialTrigger::PsCreate, 3_100_000),
        MuteEvent::None
    );
}

fn center() -> RawFrame {
    RawFrame {
        lx: 128,
        ly: 128,
        rx: 128,
        ry: 128,
        ..Default::default()
    }
}
fn wheel(target: SliderTarget, value: f32) -> RadialSession {
    let mut w = RadialSession::default();
    w.open(&center(), 0, ScreenAnchor::TopRight, target, value);
    w
}

#[test]
fn all_five_sectors_arm_tilt_and_confirm_on_release() {
    for (x, y, sector, mode) in [
        (128, 0, RadialSector::Xbox360, OutputMode::Xbox360),
        (249, 89, RadialSector::Direct, OutputMode::Direct),
        (203, 231, RadialSector::VirtualDs5, OutputMode::VirtualDs5),
        (53, 231, RadialSector::Keyboard, OutputMode::Keyboard),
        (6, 89, RadialSector::Ds4, OutputMode::Ds4),
    ] {
        let mut w = wheel(SliderTarget::Rumble, 70.0);
        assert_eq!(w.snapshot().anchor, ScreenAnchor::TopRight);
        w.update(&center(), 60_000);
        let frame = RawFrame {
            rx: x,
            ry: y,
            ..center()
        };
        assert_eq!(w.update(&frame, 70_000).confirm, None);
        assert_eq!(w.snapshot().highlighted_sector, sector);
        let encoded =
            dualfusion_ipc::encode_line(&dualfusion_ipc::IpcEvent::Radial(w.snapshot().clone()))
                .unwrap();
        assert!(dualfusion_ipc::decode_line::<dualfusion_ipc::IpcEvent>(encoded).is_ok());
        assert_eq!(w.update(&center(), 80_000).confirm, Some(mode));
        assert!(!w.snapshot().open);
        assert_eq!(w.update(&center(), 81_000).confirm, None);
    }
}

#[test]
fn neutral_gate_and_angular_and_radial_hysteresis() {
    let mut w = wheel(SliderTarget::Rumble, 70.0);
    let up = RawFrame { ry: 0, ..center() };
    w.update(&up, 59_999);
    assert_eq!(w.snapshot().highlighted_sector, RadialSector::None);
    w.update(&center(), 60_000);
    w.update(&center(), 120_000);
    w.update(&up, 130_000);
    w.update(
        &RawFrame {
            rx: 205,
            ry: 28,
            ..center()
        },
        140_000,
    );
    assert_eq!(w.snapshot().highlighted_sector, RadialSector::Xbox360);
    w.update(
        &RawFrame {
            rx: 230,
            ry: 50,
            ..center()
        },
        150_000,
    );
    assert_eq!(w.snapshot().highlighted_sector, RadialSector::Direct);
    assert_eq!(
        w.update(
            &RawFrame {
                rx: 176,
                ..center()
            },
            160_000
        )
        .confirm,
        None
    );
    assert_eq!(
        w.update(&center(), 170_000).confirm,
        Some(OutputMode::Direct)
    );
}

#[test]
fn sliders_integrate_time_and_clamp_to_target_range() {
    for (target, max) in [
        (SliderTarget::Rumble, 100.0),
        (SliderTarget::SpeakerVol, 100.0),
        (SliderTarget::A2hGain, 4.0),
    ] {
        let mut w = wheel(target, max * 0.5);
        let up = RawFrame { ly: 0, ..center() };
        let (kind, value) = w.update(&up, 50_000).slider.unwrap();
        assert_eq!(kind, target);
        assert!((value - max * 0.54).abs() < 1e-4);
        for i in 2..=20 {
            w.update(&up, i * 50_000);
        }
        assert_eq!(w.snapshot().slider_value, max);
        assert!(
            w.update(
                &RawFrame {
                    ly: 255,
                    ..center()
                },
                1_050_000
            )
            .slider
            .unwrap()
            .1 < max
        );
    }
}

#[test]
fn opening_buttons_blocked_action_edges_and_cancel_wins() {
    let mut w = RadialSession::default();
    let all = RawFrame {
        buttons: R1 | TRIANGLE | SQUARE | CROSS,
        ..center()
    };
    w.open(&all, 0, ScreenAnchor::Center, SliderTarget::Rumble, 0.0);
    assert_eq!(w.update(&all, 1_000), RadialChanges::default());
    w.update(&center(), 2_000);
    let actions = w.update(&all, 3_000);
    assert!(
        actions.quick_remap
            && actions.toggle_pause
            && actions.toggle_hide
            && actions.save_foreground
    );
    assert_eq!(w.update(&all, 4_000), RadialChanges::default());
    w.update(&center(), 5_000);
    assert_eq!(
        w.update(
            &RawFrame {
                buttons: all.buttons | CIRCLE,
                ..center()
            },
            6_000
        ),
        RadialChanges {
            cancelled: true,
            ..Default::default()
        }
    );
    assert!(!w.snapshot().open);
}
