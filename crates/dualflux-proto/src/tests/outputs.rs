use super::ramp;
use crate::{AdaptiveTriggerEffect::*, *};

#[test]
fn every_trigger_mode_overwrites_the_entire_block() {
    for (effect, expected) in [
        (Off, [5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        (
            Feedback {
                start_pos: 3,
                force: 7,
            },
            [1, 3, 7, 0, 0, 0, 0, 0, 0, 0, 0],
        ),
        (
            Weapon {
                start_pos: 2,
                end_pos: 8,
                force: 4,
            },
            [0x25, 4, 1, 4, 0, 0, 0, 0, 0, 0, 0],
        ),
        (
            Bow {
                start_zone: 2,
                end_zone: 6,
                force: 6,
                snap: 5,
            },
            [0x22, 68, 0, 46, 0, 0, 0, 0, 0, 0, 0],
        ),
        (
            Vibration {
                frequency_hz: 120,
                amplitude: 7,
                start_pos: 4,
            },
            [6, 120, 7, 4, 0, 0, 0, 0, 0, 0, 0],
        ),
        (
            MultiFeedback {
                strengths: [1, 2, 0, 3, 0, 4, 0, 5, 6, 255],
            },
            [0x21, 171, 3, 8, 132, 129, 61, 0, 0, 0, 0],
        ),
        (
            SlopeFeedback {
                start_pos: 2,
                end_pos: 5,
                start_force: 8,
                end_force: 2,
            },
            [0x21, 60, 0, 192, 187, 0, 0, 0, 0, 0, 0],
        ),
        (
            MultiVibration {
                amplitudes: [8; 10],
                frequency_hz: 77,
            },
            [0x26, 255, 3, 255, 255, 255, 63, 0, 0, 77, 0],
        ),
        (Raw(ramp()), ramp()),
    ] {
        let mut block = [0xaa; 11];
        effect.encode(&mut block);
        assert_eq!(block, expected, "{effect:?}");
    }
}

#[test]
fn slope_invalid_spans_release_and_valid_spans_round() {
    let mut bytes = [0xff; 11];
    for (start_pos, end_pos) in [(4, 4), (5, 4), (0, 10), (255, 255)] {
        SlopeFeedback {
            start_pos,
            end_pos,
            start_force: 1,
            end_force: 2,
        }
        .encode(&mut bytes);
        assert_eq!(bytes, [5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
    SlopeFeedback {
        start_pos: 0,
        end_pos: 2,
        start_force: 1,
        end_force: 255,
    }
    .encode(&mut bytes);
    // Strengths 1, 5 (4.5 rounded up), 8; force fields 0, 4, 7.
    assert_eq!(bytes, [0x21, 7, 0, 0xe0, 1, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn state_builder_sets_flags_without_crossing_field_boundaries() {
    let mut state = OutputState47::default();
    state
        .rumble(55, 180)
        .left_trigger(Off)
        .right_trigger(Feedback {
            start_pos: 4,
            force: 5,
        })
        .player_leds(0x15)
        .release_lightbar()
        .lightbar([10, 20, 30])
        .mic_led(MicLed::Pulse);
    let mut expected = [0; 47];
    expected[..4].copy_from_slice(&[0x0f, 0x15, 55, 180]);
    expected[8] = 2;
    expected[10..13].copy_from_slice(&[1, 4, 5]);
    expected[21] = 5;
    expected[38] = 2;
    expected[41] = 2;
    expected[43..].copy_from_slice(&[0x15, 10, 20, 30]);
    assert_eq!(state.0, expected);
    state.release_lightbar().mic_led(MicLed::Solid);
    assert_eq!(state.0[1], 0x19);
    assert_eq!(state.0[38] & 2, 0);
    assert_eq!(state.0[8], 1);
    state.mic_led(MicLed::Off);
    assert_eq!(state.0[8], 0);
}

#[test]
fn output_reports_wrap_sequence_and_overwrite_padding_and_crc() {
    let state = OutputState47(ramp());
    let mut usb = [0xff; 48];
    write_usb_output_02(&state, &mut usb);
    assert_eq!(usb[0], 2);
    assert_eq!(usb[1..], state.0);
    let mut bt = [0xff; 78];
    write_bt_output_31(0x12, &state, &mut bt);
    assert_eq!(bt[..3], [0x31, 0x20, 0x10]);
    assert_eq!(bt[3..50], state.0);
    assert_eq!(bt[50..74], [0; 24]);
    assert_eq!(bt[74..], [0x8b, 0x55, 0xfc, 0xc7]);
}

#[test]
fn bt_composite_owns_routing_not_triggers_or_leds() {
    let mut game = ramp::<47>();
    game[..4].copy_from_slice(&[0xff, 0x17, 255, 101]);
    game[9] = 0xff;
    let mut expected = game;
    expected[..4].copy_from_slice(&[0x0c, 0x57, 0, 0]);
    expected[38] &= !4;
    expected[9] = 0xef;
    expected[36] = 0;
    assert_eq!(
        prepare_bt_passthrough_body47(&game, 50, true, true).0,
        expected
    );
    assert_eq!(
        prepare_bt_passthrough_body47(&game, 255, false, false).0,
        game
    );
    // With the user slider at zero, drop classic rumble but retain triggers.
    expected[0] = 0x0c;
    expected[2..4].fill(0);
    expected[9] = 0xff;
    assert_eq!(
        prepare_bt_passthrough_body47(&game, 0, true, false).0,
        expected
    );
    game[1] = 0;
    assert_eq!(
        prepare_bt_passthrough_body47(&game, 100, false, true).0,
        game
    );
    assert_eq!(
        prepare_bt_passthrough_body47(&[3, 0, 1, 0], 100, true, false).0[0],
        0
    );
    assert_eq!(
        prepare_bt_passthrough_body47(&[0x0d, 0], 100, true, false).0[0],
        0x0c
    );
    assert_eq!(
        prepare_bt_passthrough_body47(&[], 0, false, false),
        OutputState47::default()
    );
}

#[test]
fn usb_passthrough_changes_only_owned_flags_and_motors() {
    let mut game = ramp::<48>();
    game[..4].copy_from_slice(&[0xff, 0xff, 201, 255]);
    for mask in 0..16 {
        let overrides = UsbOverrides {
            rumble: mask & 1 != 0,
            triggers: mask & 2 != 0,
            lightbar: mask & 4 != 0,
            mic_led: mask & 8 != 0,
        };
        let mut expected = ramp::<47>();
        expected[..4].copy_from_slice(&[0xff, 0xff, 100, 127]);
        if overrides.rumble {
            expected[0] ^= 3;
            expected[38] &= !4;
            expected[2..4].fill(0);
        }
        if overrides.triggers {
            expected[0] ^= 12;
        }
        if overrides.lightbar {
            expected[1] ^= 12;
        }
        if overrides.mic_led {
            expected[1] ^= 1;
        }
        assert_eq!(
            prepare_usb_passthrough_body47(&game, 50, overrides),
            Some(OutputState47(expected))
        );
    }
}

#[test]
fn usb_passthrough_skips_empty_updates_but_keeps_flag2() {
    let overrides = UsbOverrides {
        rumble: true,
        ..Default::default()
    };
    assert_eq!(
        prepare_usb_passthrough_body47(&[4; 3], 100, overrides),
        None
    );
    assert_eq!(
        prepare_usb_passthrough_body47(&[3, 0, 90, 90], 100, overrides),
        None
    );
    let mut game = [0; 47];
    game[2] = 99;
    game[38] = 1;
    assert_eq!(
        prepare_usb_passthrough_body47(&game, 50, overrides),
        Some(OutputState47(game))
    );
    let short =
        prepare_usb_passthrough_body47(&[1, 0, 255, 100], 80, UsbOverrides::default()).unwrap();
    assert_eq!(short.0[..4], [1, 0, 204, 80]);
    assert_eq!(short.0[4..], [0; 43]);
}

#[test]
fn enhanced_rumble_survives_led_merge_in_both_orders_and_obeys_pcm() {
    let mut game = OutputState47::default();
    game.0[38] = 4;
    game.0[2..4].copy_from_slice(&[201, 120]);
    let scaled = prepare_usb_passthrough_body47(&game.0, 50, UsbOverrides::default()).unwrap();
    assert_eq!(scaled.0[2..4], [100, 60]);
    let mut led = OutputState47::default();
    led.lightbar([1, 2, 3]);
    let mut both = led;
    both.merge(scaled);
    let mut reverse = scaled;
    reverse.merge(led);
    assert_eq!(both, reverse);
    assert_eq!((both.0[38], both.0[41]), (6, 2));
    let mut release = OutputState47::default();
    release.release_lightbar();
    both.merge(release);
    assert_eq!((both.0[1], both.0[38]), (8, 4));
    assert_eq!(both.0[2..4], [100, 60]);
    assert!(both.has_rumble());
    assert_eq!(
        prepare_bt_passthrough_body47(&game.0, 0, false, false).0[2..4],
        [0, 0]
    );
    let pcm = prepare_bt_passthrough_body47(&game.0, 100, true, false);
    assert!(!pcm.has_rumble());
    assert_eq!(pcm.0[2..4], [0, 0]);
    let mut classic = OutputState47::default();
    classic.rumble(4, 5);
    both.merge(classic);
    assert_eq!(both.0[38] & 4, 0);
}
