use super::*;
use dualfusion_ipc::{OutputMode, ScreenAnchor::*};

#[test]
fn seven_anchors_on_deck_and_laptop() {
    for screen in [Size(1280, 800), Size(2560, 1600)] {
        for size in [Size::FULL, Size::TOAST] {
            let w = (screen.0 - size.0) as i32;
            let h = (screen.1 - size.1) as i32;
            let anchors = [
                TopLeft,
                TopCenter,
                TopRight,
                Center,
                BottomLeft,
                BottomCenter,
                BottomRight,
            ];
            let expected = [
                (18, 18),
                (w / 2, 18),
                (w - 18, 18),
                (w / 2, h / 2),
                (18, h - 18),
                (w / 2, h - 18),
                (w - 18, h - 18),
            ];
            for (anchor, pos) in anchors.into_iter().zip(expected) {
                assert_eq!(position(screen, size, anchor), pos);
            }
        }
    }
    assert_eq!(Size::FULL.fit(Size(420, 320)), Size(420, 320));
    assert_eq!(
        position(Size(420, 320), Size(420, 320), BottomRight),
        (0, 0)
    );
}

#[test]
fn wheel_and_standalone_toast_use_independent_positions() {
    let anchors = [
        TopLeft,
        TopCenter,
        TopRight,
        Center,
        BottomLeft,
        BottomCenter,
        BottomRight,
    ];
    let screen = Size(1280, 800);
    for hud_anchor in anchors {
        for radial_anchor in anchors {
            let scene = Scene {
                hud_anchor,
                radial_anchor,
                ..Scene::default()
            };
            let mut f = Frame::demo(OutputMode::Direct);
            for alpha in [1.0, 0.5, 0.0] {
                f.wheel_alpha = alpha;
                let expected = if alpha == 0.0 {
                    hud_anchor
                } else {
                    radial_anchor
                };
                assert_eq!(
                    position(screen, f.size(), frame_anchor(&f, &scene)),
                    position(screen, f.size(), expected)
                );
            }
        }
    }
}

#[test]
fn auto_detection_prefers_gamescope_then_wayland_then_x11() {
    let detect = |keys: &[&str], atom| choose(|k| keys.contains(&k), || atom);
    for hint in ["GAMESCOPE_WAYLAND_DISPLAY", "STEAM_GAMEPADUI"] {
        assert_eq!(
            detect(&["DISPLAY", "WAYLAND_DISPLAY", hint], false),
            Kind::Gamescope
        );
    }
    assert_eq!(
        detect(&["DISPLAY", "WAYLAND_DISPLAY"], true),
        Kind::Gamescope
    );
    assert_eq!(
        detect(&["DISPLAY", "WAYLAND_DISPLAY"], false),
        Kind::Wayland
    );
    assert_eq!(detect(&["WAYLAND_SOCKET"], false), Kind::Wayland);
    assert_eq!(detect(&["DISPLAY"], false), Kind::Gamescope);
    assert_eq!(
        detect(&["WAYLAND_DISPLAY", "STEAM_GAMEPADUI"], false),
        Kind::Wayland
    );
}

#[test]
fn fades_interpolate_by_time_and_idle_needs_no_redraw() {
    let now = Instant::now();
    let idle = Scene::default();
    let (f, moving) = animate(&idle.frame, idle, 0.05, now);
    assert!(!moving && !f.visible());
    let mut target = Frame::demo(OutputMode::Keyboard);
    target.toast_alpha = 0.0;
    let scene = Scene {
        frame: target,
        toast: Some(now),
        ..idle
    };
    let time = now + Duration::from_millis(100);
    let (mid, active) = animate(&idle.frame, scene, 0.01, time);
    assert!(active && mid.wheel_alpha > 0.0 && mid.wheel_alpha < 1.0);
    assert!(mid.toast_alpha > 0.0 && mid.iris < 1.0);
    let (second, _) = animate(&mid, scene, 0.01, time);
    let (whole, _) = animate(&idle.frame, scene, 0.02, time);
    assert!((second.pop[3] - whole.pop[3]).abs() < 0.0001);
    assert!(second.slider > mid.slider && second.slider < target.slider);
    let mut f = whole;
    for _ in 0..30 {
        f = animate(&f, idle, 0.02, time).0;
    }
    assert!(!f.visible());
    assert!(!animate(&f, idle, 0.01, time).1);
    let mut toast = idle;
    toast.toast = Some(now);
    assert!(
        !animate(&f, toast, 0.01, now + Duration::from_secs(3))
            .0
            .visible()
    );
}

#[test]
fn argb_conversion_preserves_premultiplication() {
    let mut frame = Frame::demo(OutputMode::Direct);
    frame.wheel_alpha = 0.0;
    let size = frame.size();
    let image = renderer::render(&frame, size).unwrap();
    let le = pixels(&frame, size, true).unwrap();
    let be = pixels(&frame, size, false).unwrap();
    for (([r, g, b, a], l), h) in image
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(le.as_chunks::<4>().0)
        .zip(be.as_chunks::<4>().0)
    {
        assert_eq!(l, &[*b, *g, *r, *a]);
        assert_eq!(h, &[*a, *r, *g, *b]);
    }
}
