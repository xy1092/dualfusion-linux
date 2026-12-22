use super::{bt_fixture, ramp};
use crate::{bt_audio::*, *};
use std::f64::consts::TAU;

#[test]
fn butterworth_pass_band_cutoff_and_stop_band() {
    // Compare steady-state RMS over a whole number of cycles at each frequency.
    fn gain(hz: f64) -> f64 {
        let mut lpf = BiquadLpf::default();
        let mut power = 0.0;
        for i in 0..9600 {
            let y = lpf.process((TAU * hz * f64::from(i) / 48000.0).sin());
            if i >= 4800 {
                power += y * y;
            }
        }
        (power / 2400.0).sqrt()
    }
    assert!((gain(100.0) - 1.0).abs() < 0.001);
    assert!((gain(1150.0) - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    assert!(gain(8000.0) < 0.02);
}

#[test]
fn haptics_are_signed_interleaved_and_keep_filter_history() {
    let mut l = BiquadLpf::default();
    let mut r = BiquadLpf::default();
    let mut out = [0xff; 64];
    let silence = [[0, 0]; 512];
    decimate_512_to_32_haptics(&silence, &mut l, &mut r, &mut out);
    assert_eq!(out, [0; 64]);
    let signal = [[i16::MAX, i16::MIN]; 512];
    decimate_512_to_32_haptics(&signal, &mut l, &mut r, &mut out);
    assert!(out[0] > 0 && out[0] < 127);
    assert_eq!(out[1] as i8, -(out[0] as i8));
    // Persistent DC must decay, including across packet boundaries.
    assert!(out[62] < out[8]);
    for _ in 0..32 {
        decimate_512_to_32_haptics(&signal, &mut l, &mut r, &mut out);
    }
    assert_eq!(out, [0; 64]);
    decimate_512_to_32_haptics(&silence, &mut l, &mut r, &mut out);
    assert!((out[0] as i8) < 0);
    for _ in 0..32 {
        decimate_512_to_32_haptics(&silence, &mut l, &mut r, &mut out);
    }
    assert_eq!(out, [0; 64]);
}

#[test]
fn sub_lsb_texture_survives_leaky_error_feedback() {
    let mut out = [0; 64];
    let weak = std::array::from_fn(|i| [if i < 256 { 80 } else { -80 }, 0]);
    decimate_512_to_32_haptics(
        &weak,
        &mut BiquadLpf::default(),
        &mut BiquadLpf::default(),
        &mut out,
    );
    assert!(out.contains(&1) && out.contains(&255));
    assert!(out.iter().skip(1).step_by(2).all(|&v| v == 0));
}

#[test]
fn decimation_samples_the_last_frame_of_each_group_without_crosstalk() {
    let mut input = [[0; 2]; 512];
    input[15][1] = i16::MAX;
    let mut out = [0; 64];
    decimate_512_to_32_haptics(
        &input,
        &mut BiquadLpf::default(),
        &mut BiquadLpf::default(),
        &mut out,
    );
    assert_eq!(out[..2], [0, 1]);
    assert!(out.iter().step_by(2).all(|&sample| sample == 0));
    assert_ne!(out[3], 0);
}

#[test]
fn resampling_preserves_endpoints_and_rounds_both_channels() {
    let input = std::array::from_fn(|i| {
        let edge = if i % 2 == 0 { i16::MIN } else { i16::MAX };
        [edge, (i as i16 - 250) * 100]
    });
    let mut out = [[0; 2]; 480];
    resample_512_to_480_stereo(&input, &mut out);
    assert_eq!(out[0], input[0]);
    assert_eq!(out[479], input[511]);
    for (i, frame) in out.iter().enumerate() {
        let position = i as f64 * 511.0 / 479.0;
        let a = input[position.floor() as usize];
        let b = input[position.ceil() as usize];
        for ch in 0..2 {
            let expected =
                f64::from(a[ch]) * (1.0 - position.fract()) + f64::from(b[ch]) * position.fract();
            assert_eq!(frame[ch], expected.round() as i16);
        }
    }
    resample_512_to_480_stereo(&[[i16::MIN, i16::MAX]; 512], &mut out);
    assert_eq!(out, [[i16::MIN, i16::MAX]; 480]);
}

#[test]
fn report_32_matches_haptics_only_reference_and_clears_reused_buffer() {
    let mut out = [0xff; 142];
    write_bt_report_32(0x12, BtAudioConfig::default(), &ramp(), None, &mut out);
    assert_eq!(
        out[..13],
        [0x32, 0x20, 0x91, 7, 0xfe, 0, 0, 0, 0, 0x20, 0x12, 0x92, 64]
    );
    assert_eq!(out[13..77], ramp::<64>());
    assert_eq!(out[77..138], [0; 61]);
    assert_eq!(out[138..], [0x9e, 0x24, 0xa3, 0xd3]);
}

#[test]
fn report_32_optional_compact_state_has_no_overlap_with_haptics() {
    let mut out = [0xff; 142];
    let state = OutputState47(ramp());
    write_bt_report_32(
        0x12,
        BtAudioConfig::default(),
        &ramp(),
        Some(&state),
        &mut out,
    );
    assert_eq!(out[13..77], ramp::<64>());
    assert_eq!(out[77..79], [0x90, 47]);
    assert_eq!(out[79..126], state.0);
    assert_eq!(out[126..138], [0; 12]);
    assert_eq!(out[138..], [0xf7, 0x33, 0x60, 0xb7]);
}

#[test]
fn report_36_speaker_without_state_uses_minimum_depth() {
    let mut out = [0xff; 398];
    write_bt_report_36(
        0x12,
        BtAudioConfig::default(),
        &ramp(),
        &ramp(),
        false,
        None,
        &mut out,
    );
    assert_eq!(
        out[..13],
        [
            0x36, 0x20, 0x91, 7, 0xfe, 0x50, 0x50, 0x50, 0x50, 0x50, 0x12, 0x92, 64
        ]
    );
    assert_eq!(out[13..77], ramp::<64>());
    assert_eq!(out[77..79], [0x93, 200]);
    assert_eq!(out[79..279], ramp::<200>());
    assert_eq!(out[279..394], [0; 115]);
    assert_eq!(out[394..], [0x83, 0x35, 0x98, 0xbf]);
}

#[test]
fn report_36_headset_duplex_with_padded_state() {
    let mut out = [0xff; 398];
    let config = BtAudioConfig {
        duplex_mic: true,
        buffer_depth: 0x60,
    };
    let state = OutputState47(ramp());
    write_bt_report_36(0x12, config, &ramp(), &ramp(), true, Some(&state), &mut out);
    assert_eq!(
        out[..13],
        [
            0x36, 0x20, 0x91, 7, 0xff, 0x60, 0x60, 0x60, 0x60, 0x60, 0x12, 0x90, 63
        ]
    );
    assert_eq!(out[13..60], state.0);
    assert_eq!(out[60..76], [0; 16]);
    assert_eq!(out[76..78], [0x92, 64]);
    assert_eq!(out[78..142], ramp::<64>());
    assert_eq!(out[142..144], [0x96, 200]);
    assert_eq!(out[144..344], ramp::<200>());
    assert_eq!(out[344..394], [0; 50]);
    assert_eq!(out[394..], [0x21, 0x98, 0x37, 0x87]);
}

#[test]
fn mic_demux_excludes_crc_and_distinguishes_ly_from_toc() {
    let mut packet = bt_fixture();
    assert_eq!(packet[3], 0xd4);
    assert_eq!(extract_bt_mic_d4_subpacket(&packet), None);
    packet[1] = 0x10;
    assert_eq!(extract_bt_mic_d4_subpacket(&packet), Some(&packet[3..74]));
    assert_eq!(
        parse_bt_input_with_crc(&packet, false),
        Err(ProtoError::NotGamepad)
    );
    packet[1] = 0x11;
    packet[4..6].copy_from_slice(&[0xff, 0xfe]);
    assert_eq!(extract_bt_mic_d4_subpacket(&packet), Some(&packet[3..74]));
    for len in 0..16 {
        assert_eq!(extract_bt_mic_d4_subpacket(&packet[..len]), None);
    }
    packet[3] = 0xd3;
    assert_eq!(extract_bt_mic_d4_subpacket(&packet), None);
    packet[3] = 0xd4;
    packet[0] = 1;
    assert_eq!(extract_bt_mic_d4_subpacket(&packet), None);
}

#[test]
fn ambiguous_d4_stick_pose_requires_duplex_but_dedicated_mic_never_maps() {
    let mut bytes = bt_fixture();
    bytes[3..6].copy_from_slice(&[0xd4, 0xff, 0xfe]);
    for tag in [0x11, 0x10] {
        bytes[1] = tag;
        let crc = crc32_bt(BT_INPUT, &bytes[..74]);
        bytes[74..].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(parse_bt_gamepad(&bytes, true), Err(ProtoError::NotGamepad));
        assert_eq!(parse_bt_gamepad(&bytes, false).is_ok(), tag == 0x11);
        bytes[74] ^= 1;
        assert!(parse_bt_gamepad(&bytes, false).is_err());
    }
}
