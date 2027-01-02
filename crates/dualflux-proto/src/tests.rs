use crate::{buttons::*, *};

mod audio;
mod outputs;

fn ramp<const N: usize>() -> [u8; N] {
    std::array::from_fn(|i| i as u8)
}

// Fixed vectors and all report trailers below were computed independently
// with zlib.crc32(seed_byte + payload), not with the encoder under test.
#[test]
fn ieee_transaction_seeds() {
    assert_eq!(crc32_bt(b'1', b"23456789"), 0xcbf4_3926);
    for (seed, empty, digits, all) in [
        (BT_INPUT, 0x73d3_7cf3, 0x88ed_2411, 0x4181_b508),
        (BT_OUTPUT, 0xeada_2d49, 0x63da_9f12, 0x5509_cdd3),
        (BT_FEATURE, 0x9ddd_1ddf, 0x8c18_f42c, 0x5971_e59a),
    ] {
        assert_eq!(crc32_bt(seed, &[]), empty);
        assert_eq!(crc32_bt(seed, b"123456789"), digits);
        assert_eq!(crc32_bt(seed, &ramp::<256>()), all);
    }
}

fn usb_fixture() -> [u8; 64] {
    let mut usb = [0; 64];
    usb[..11].copy_from_slice(&[1, 12, 212, 33, 44, 55, 66, 77, 0x21, 0x91, 0xff]);
    usb[16..32].copy_from_slice(&[
        0, 0x80, 0xff, 0x7f, 0xff, 0xff, 0x34, 0x12, 0, 0, 0xfe, 0xff, 0xef, 0xcd, 0xab, 0x89,
    ]);
    usb[33..41].copy_from_slice(&[0x7f, 0x7f, 0x77, 0x43, 0x82, 0x23, 0x61, 0x45]);
    usb[53] = 0x17;
    usb
}

fn bt_fixture() -> [u8; 78] {
    let mut bt = [0; 78];
    bt[..2].copy_from_slice(&[0x31, 0xa1]);
    bt[2..65].copy_from_slice(&usb_fixture()[1..]);
    bt[74..].copy_from_slice(&[0x67, 0x34, 0x72, 0xe5]);
    bt
}

#[test]
fn usb_and_bt_share_fields_but_not_offsets() {
    let expected = RawFrame {
        lx: 12,
        ly: 212,
        rx: 33,
        ry: 44,
        l2: 55,
        r2: 66,
        sequence: 77,
        buttons: UP
            | RIGHT
            | CROSS
            | L1
            | CREATE
            | R3
            | PS
            | TOUCH_CLICK
            | MUTE
            | FN_L
            | FN_R
            | LB
            | RB,
        gyro: [i16::MIN, i16::MAX, -1],
        accel: [0x1234, 0, -2],
        sensor_timestamp: 0x89ab_cdef,
        touch: [
            TouchPoint {
                active: true,
                id: 127,
                x: 1919,
                y: 1079,
            },
            TouchPoint {
                active: false,
                id: 2,
                x: 0x123,
                y: 0x456,
            },
        ],
        battery: BatteryState {
            percent: 75,
            charging: true,
            full: false,
        },
        is_basic_bt: false,
    };
    assert_eq!(parse_usb_input(&usb_fixture()), Ok(expected));
    assert_eq!(parse_bt_input(&bt_fixture()), Ok(expected));
}

#[test]
fn full_bt_crc_is_opt_out_not_opt_in() {
    let mut bt = bt_fixture();
    bt[74] ^= 1;
    assert_eq!(parse_bt_input(&bt), Err(ProtoError::InvalidCrc));
    assert_eq!(
        parse_bt_input_with_crc(&bt, false),
        parse_usb_input(&usb_fixture())
    );
    bt[74] ^= 1;
    bt[7] ^= 1;
    assert_eq!(parse_bt_input(&bt), Err(ProtoError::InvalidCrc));
    bt[1] = 0x42;
    assert_eq!(
        parse_bt_input_with_crc(&bt, false),
        Err(ProtoError::NotGamepad)
    );
}

#[test]
fn invalid_ids_and_lengths_never_index_a_short_slice() {
    use ProtoError::*;
    let mut bytes = [0; 79];
    for n in 0..=79 {
        bytes[0] = 1;
        if n != 64 {
            assert_eq!(parse_usb_input(&bytes[..n]), Err(InvalidLength));
        }
        if n != 10 {
            assert_eq!(parse_bt_input(&bytes[..n]), Err(InvalidLength));
        }
        bytes[0] = 0x31;
        if n != 78 {
            assert_eq!(parse_bt_input(&bytes[..n]), Err(InvalidLength));
        }
    }
    assert_eq!(parse_usb_input(&bytes[..64]), Err(InvalidReportId));
    bytes[0] = 0x32;
    assert_eq!(parse_bt_input(&bytes[..78]), Err(InvalidReportId));
}

#[test]
fn all_basic_counter_values_preserve_only_ps_and_click() {
    for b in 0..=u8::MAX {
        let basic = [1, 10, 20, 30, 40, 0x88, 0x42, b, 100, 200];
        let special = [0, PS, TOUCH_CLICK, PS | TOUCH_CLICK][(b & 3) as usize];
        let frame = parse_bt_input(&basic).unwrap();
        assert_eq!(
            frame,
            RawFrame {
                lx: 10,
                ly: 20,
                rx: 30,
                ry: 40,
                l2: 100,
                r2: 200,
                sequence: b >> 2,
                buttons: TRIANGLE | R1 | L3 | special,
                is_basic_bt: true,
                ..Default::default()
            }
        );
    }
}

#[test]
fn hat_and_each_physical_button_are_independent() {
    let mut bytes = [0; 64];
    bytes[0] = 1;
    for (hat, mask) in [
        UP,
        UP | RIGHT,
        RIGHT,
        RIGHT | DOWN,
        DOWN,
        DOWN | LEFT,
        LEFT,
        LEFT | UP,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ]
    .into_iter()
    .enumerate()
    {
        bytes[8] = hat as u8;
        assert_eq!(parse_usb_input(&bytes).unwrap().buttons, mask);
    }
    for (i, mask) in [
        SQUARE,
        CROSS,
        CIRCLE,
        TRIANGLE,
        L1,
        R1,
        L2,
        R2,
        CREATE,
        OPTIONS,
        L3,
        R3,
        PS,
        TOUCH_CLICK,
        MUTE,
        0,
        FN_L,
        FN_R,
        LB,
        RB,
    ]
    .into_iter()
    .enumerate()
    {
        bytes[8..11].copy_from_slice(&[8, 0, 0]);
        let bit = i + 4;
        bytes[8 + bit / 8] |= 1 << (bit % 8);
        assert_eq!(parse_usb_input(&bytes).unwrap().buttons, mask);
    }
}

#[test]
fn touch_slots_use_independent_activity_ids_and_bounds() {
    let mut bytes = usb_fixture();
    bytes[33] |= 0x80;
    bytes[37..41].copy_from_slice(&[3, 0x23, 0x61, 0x35]);
    let [first, second] = parse_usb_input(&bytes).unwrap().touch;
    assert!(!first.active);
    assert_eq!(
        second,
        TouchPoint {
            active: true,
            id: 3,
            x: 0x123,
            y: 0x356
        }
    );
    bytes[33..41].copy_from_slice(&[1, 0x80, 7, 0, 2, 0, 0x80, 0x43]);
    assert!(
        parse_usb_input(&bytes)
            .unwrap()
            .touch
            .iter()
            .all(|p| !p.active)
    );
}

#[test]
fn battery_rounding_charging_full_and_saturation() {
    let mut bytes = usb_fixture();
    for (status, percent, charging, full) in [
        (0, 5, false, false),
        (0x19, 95, true, false),
        (0x1a, 100, true, false),
        (0x2a, 100, false, true),
        (0x20, 100, false, true),
        (0x30, 0, false, false),
        (0xff, 0, false, false),
    ] {
        bytes[53] = status;
        assert_eq!(
            parse_usb_input(&bytes).unwrap().battery,
            BatteryState {
                percent,
                charging,
                full
            }
        );
    }
}
