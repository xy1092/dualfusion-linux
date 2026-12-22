use super::*;

fn check_rgba(image: &Pixmap) {
    let data = image.data().as_chunks::<4>().0;
    assert!(data.iter().all(|[r, g, b, a]| r <= a && g <= a && b <= a));
    assert!(data.iter().any(|p| p[3] == 255));
    assert!(data.iter().any(|p| p[3] > 0 && p[3] < 255));
    assert_eq!(data[0], [0; 4]);
}

fn contains(image: &Pixmap, rgb: Rgb) -> bool {
    let [_, r, g, b] = rgb.to_be_bytes();
    image.data().as_chunks::<4>().0.contains(&[r, g, b, 255])
}

#[test]
fn every_mode_has_a_distinct_popped_arc_and_all_protocol_colors() {
    let palette = [0x10b981, 0x38bdf8, 0x6366f1, 0xf59e0b, 0xf43f5e];
    for (i, mode) in MODES.into_iter().enumerate() {
        let frame = Frame::demo(mode);
        let image = render(&frame, Size::FULL).unwrap();
        check_rgba(&image);
        for hue in palette {
            assert!(contains(&image, hue), "{mode:?}: {hue:x}");
        }
        // Sample the center of the popped outer ring, not the labels or toast.
        let (x, y) = polar(CENTER, 202.0, -90.0 + 72.0 * i as f32);
        let pixel = image.pixel(x as u32, y as u32).unwrap();
        assert_eq!(
            u32::from_be_bytes([0, pixel.red(), pixel.green(), pixel.blue()]),
            palette[i]
        );
    }
}

#[test]
fn paused_edge_waiting_and_toast_states() {
    let mut f = Frame::demo(OutputMode::VirtualDs5);
    f.model = ControllerModel::DualSenseEdge;
    f.wheel_alpha = 0.0;
    assert_eq!(f.size(), Size::TOAST);
    f.hud_enabled = false;
    assert!(!f.visible());
    let hidden = render(&f, f.size()).unwrap();
    assert!(hidden.data().iter().all(|byte| *byte == 0));
    f.hud_enabled = true;
    let normal = render(&f, f.size()).unwrap();
    check_rgba(&normal);
    assert!(contains(&normal, 0x9333ea) && contains(&normal, 0xc084fc));
    f.paused = true;
    let paused = render(&f, f.size()).unwrap();
    check_rgba(&paused);
    assert!(contains(&paused, 0x64748b));
    assert_ne!(normal.data(), paused.data());
    f.model = ControllerModel::None;
    f.paused = false;
    let waiting = render(&f, f.size()).unwrap();
    check_rgba(&waiting);
    assert_ne!(paused.data(), waiting.data());
    f.wheel_alpha = 1.0;
    f.paused = true;
    f.toast_alpha = 0.0;
    let muted = render(&f, f.size()).unwrap();
    check_rgba(&muted);
    assert!(!contains(&muted, INDIGO));
    assert_eq!(muted.pixel(386, 52).unwrap().alpha(), 0);
}

#[test]
fn png_is_repeatable_and_decodes_with_transparent_corners() {
    let f = Frame::demo(OutputMode::Keyboard);
    let png = render(&f, f.size()).unwrap().encode_png().unwrap();
    assert_eq!(png, render(&f, f.size()).unwrap().encode_png().unwrap());
    let decoded = Pixmap::decode_png(&png).unwrap();
    assert_eq!(Size(decoded.width(), decoded.height()), Size::FULL);
    check_rgba(&decoded);
    for (x, y) in [(86, 300), (664, 320), (386, 581), (386, 52), (386, 320)] {
        assert!(decoded.pixel(x, y).unwrap().alpha() > 200);
    }
}

#[test]
fn slider_limits_battery_and_group_opacity() {
    let mut f = Frame::demo(OutputMode::Ds4);
    f.battery = Some(10);
    f.charging = true;
    f.toast_alpha = 0.0;
    f.target = SliderTarget::SpeakerVol;
    f.slider = 0.0;
    let empty = render(&f, f.size()).unwrap();
    assert!(contains(&empty, CORAL));
    f.slider = 1.0;
    f.target = SliderTarget::A2hGain;
    f.wheel_alpha = 0.5;
    let faded = render(&f, f.size()).unwrap();
    assert_ne!(faded.data(), empty.data());
    assert!(faded.pixels().iter().all(|v| v.alpha() <= 128));
}
