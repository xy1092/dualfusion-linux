//! Packed events from linux/uhid.h. The kernel zero-extends short writes.
//! Feature sizes: Linux hid-playstation.c and hid-tools sony_gamepad.py.
mod xbox;

use super::{hidraw::Device, open, report};
use dualfusion_core::Xbox360Output;
use dualfusion_proto::{self as proto, ControllerModel, OutputState47, RawFrame, TouchPoint};
use std::{
    fs::File,
    io::{self, Read},
};
use xbox::XBOX_SERIES_BT_DESC;

const DESTROY: u32 = 1;
const OUTPUT: u32 = 6;
const GET_REPORT: u32 = 9;
const GET_REPLY: u32 = 10;
const CREATE2: u32 = 11;
const INPUT2: u32 = 12;
const SET_REPORT: u32 = 13;
const SET_REPLY: u32 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pad {
    Xbox,
    Ds4,
    Ds5,
    Edge,
}
impl Pad {
    fn identity(self) -> (u16, &'static str) {
        match self {
            Self::Xbox => (0x0b13, "Xbox Wireless Controller"),
            Self::Ds4 => (
                proto::DS4_V2_PID,
                "Sony Interactive Entertainment Wireless Controller",
            ),
            Self::Ds5 => (
                proto::DUALSENSE_PID,
                "Sony Interactive Entertainment DualSense Wireless Controller",
            ),
            Self::Edge => (
                proto::DUALSENSE_EDGE_PID,
                "Sony Interactive Entertainment DualSense Edge Wireless Controller",
            ),
        }
    }
    /// Native USB descriptors can be reused verbatim. Build the equivalent
    /// USB collection for wireless devices and DS4 emulation (not BT 0x31).
    fn descriptor(self) -> Vec<u8> {
        if self == Self::Xbox {
            return XBOX_SERIES_BT_DESC.to_vec();
        }
        let ds4 = self == Self::Ds4;
        let mut d = vec![
            0x05, 1, 0x09, 5, 0xa1, 1, 0x85, 1, 0x15, 0, 0x26, 255, 0, 0x75, 8, 0x09, 0x30, 0x09,
            0x31, 0x09, 0x32, 0x09, 0x35,
        ];
        if ds4 {
            d.extend([0x95, 4, 0x81, 2]);
        } else {
            d.extend([
                0x09, 0x33, 0x09, 0x34, 0x95, 6, 0x81, 2, 0x06, 0, 0xff, 0x09, 0x20, 0x95, 1, 0x81,
                2,
            ]);
        }
        // Hat with null state; buttons and vendor bits fill the next bytes.
        let count = if ds4 { 14 } else { 15 };
        d.extend([
            0x05,
            1,
            0x09,
            0x39,
            0x25,
            7,
            0x35,
            0,
            0x46,
            0x3b,
            1,
            0x65,
            0x14,
            0x75,
            4,
            0x95,
            1,
            0x81,
            0x42,
            0x65,
            0,
            0x45,
            0,
            0x05,
            9,
            0x19,
            1,
            0x29,
            count,
            0x25,
            1,
            0x75,
            1,
            0x95,
            count,
            0x81,
            2,
            0x06,
            0,
            0xff,
            0x09,
            0x21,
            0x95,
            if ds4 { 6 } else { 13 },
            0x81,
            2,
            0x26,
            255,
            0,
            0x75,
            8,
        ]);
        if ds4 {
            d.extend([0x05, 1, 0x09, 0x33, 0x09, 0x34, 0x95, 2, 0x81, 2]);
        }
        d.extend([
            0x06,
            0,
            0xff,
            0x09,
            0x22,
            0x95,
            if ds4 { 54 } else { 52 },
            0x81,
            2,
            0x85,
            if ds4 { 5 } else { 2 },
            0x09,
            0x23,
            0x95,
            if ds4 { 31 } else { 47 },
            0x91,
            2,
        ]);
        let features: &[(u8, u8)] = if ds4 {
            &[
                (4, 36),
                (2, 36),
                (8, 3),
                (16, 4),
                (17, 2),
                (18, 15),
                (19, 22),
                (20, 16),
                (21, 44),
                (128, 6),
                (129, 6),
                (130, 5),
                (131, 1),
                (132, 4),
                (133, 6),
                (134, 6),
                (135, 35),
                (136, 63),
                (137, 2),
                (144, 5),
                (145, 3),
                (146, 3),
                (147, 12),
                (148, 63),
                (160, 6),
                (161, 1),
                (162, 1),
                (163, 48),
                (164, 13),
                (240, 63),
                (241, 63),
                (242, 15),
                (167, 1),
                (168, 1),
                (169, 8),
                (170, 1),
                (171, 57),
                (172, 57),
                (173, 11),
                (174, 1),
                (175, 2),
                (176, 63),
                (224, 2),
                (179, 63),
                (180, 63),
                (181, 63),
                (208, 63),
                (212, 63),
            ]
        } else {
            &[
                (5, 40),
                (8, 47),
                (9, 19),
                (10, 26),
                (32, 63),
                (33, 4),
                (34, 63),
                (128, 63),
                (129, 63),
                (130, 9),
                (131, 63),
                (132, 63),
                (133, 2),
                (160, 1),
                (224, 63),
                (240, 63),
                (241, 63),
                (242, 15),
            ]
        };
        for &(id, len) in features {
            d.extend([0x85, id, 0x09, id, 0x95, len, 0xb1, 2]);
        }
        d.push(0xc0);
        d
    }
}

fn put16(dst: &mut [u8], offset: usize, value: u16) {
    dst[offset..offset + 2].copy_from_slice(&value.to_ne_bytes());
}
fn get16(src: &[u8], offset: usize) -> usize {
    u16::from_ne_bytes([src[offset], src[offset + 1]]) as usize
}
fn put32(dst: &mut [u8], offset: usize, value: u32) {
    dst[offset..offset + 4].copy_from_slice(&value.to_ne_bytes());
}

fn create_event(pad: Pad, descriptor: &[u8]) -> Vec<u8> {
    let mut out = vec![0; 280 + descriptor.len()];
    put32(&mut out, 0, CREATE2);
    let (pid, name) = pad.identity();
    out[4..4 + name.len()].copy_from_slice(name.as_bytes());
    let (phys, serial, bus, vendor, version) = if pad == Pad::Xbox {
        (
            "dualfusion/xbox",
            "df:04:5e:0b:13:02".to_owned(),
            5,
            proto::MICROSOFT_VID,
            0x050f,
        )
    } else {
        (
            "dualfusion/usb",
            format!("02:44:46:00:{:02x}:{:02x}", pid >> 8, pid as u8),
            3,
            proto::SONY_VID,
            0x100,
        )
    };
    out[132..132 + phys.len()].copy_from_slice(phys.as_bytes());
    out[196..196 + serial.len()].copy_from_slice(serial.as_bytes());
    put16(&mut out, 260, descriptor.len() as u16);
    put16(&mut out, 262, bus);
    put32(&mut out, 264, vendor.into());
    put32(&mut out, 268, pid.into());
    put32(&mut out, 272, version);
    out[280..].copy_from_slice(descriptor);
    out
}

fn pack_point(p: TouchPoint, dst: &mut [u8]) {
    dst[0] = (p.id & 127) | if p.active { 0 } else { 128 };
    dst[1] = p.x as u8;
    dst[2] = ((p.x >> 8) as u8 & 15) | ((p.y as u8) << 4);
    dst[3] = (p.y >> 4) as u8;
}

/// DS4 Y scaling already happened in dualfusion-core. Preserve sensor and
/// touch fields for both USB emulations.
fn input(frame: &RawFrame, ds4: bool) -> [u8; 64] {
    let mut out = [0; 64];
    out[0] = 1;
    out[1..5].copy_from_slice(&[frame.lx, frame.ly, frame.rx, frame.ry]);
    let [face, shoulders, special, _] = frame.buttons.to_le_bytes();
    let hat = match face & 15 {
        1 => 0,
        3 => 1,
        2 => 2,
        6 => 3,
        4 => 4,
        12 => 5,
        8 => 6,
        9 => 7,
        _ => 8,
    };
    let offset = if ds4 { 5 } else { 8 };
    out[offset..offset + 3].copy_from_slice(&[
        (face & 0xf0) | hat,
        shoulders,
        if ds4 {
            (special & 3) | (frame.sequence << 2)
        } else {
            special & 0xf7
        },
    ]);
    let level = (frame.battery.percent / 10).min(10);
    if ds4 {
        out[8..10].copy_from_slice(&[frame.l2, frame.r2]);
        out[10..12].copy_from_slice(&((frame.sensor_timestamp >> 4) as u16).to_le_bytes());
        out[12] = 0x20;
        out[30] = 0x10 | if frame.battery.full { 11 } else { level };
        out[33] = 1;
        out[34] = frame.sequence;
        for i in [44, 48, 53, 57] {
            out[i] = 128;
        }
    } else {
        out[5..8].copy_from_slice(&[frame.l2, frame.r2, frame.sequence]);
        out[28..32].copy_from_slice(&frame.sensor_timestamp.to_le_bytes());
        out[41] = frame.sequence;
        out[53] = level
            | if frame.battery.percent == 0 && !frame.battery.full {
                0xf0 // no battery sample (basic BT or unknown/error status)
            } else if frame.battery.full {
                0x20
            } else if frame.battery.charging {
                0x10
            } else {
                0
            };
    }
    let imu = if ds4 { 13 } else { 16 };
    for (i, v) in frame.gyro.iter().chain(&frame.accel).enumerate() {
        out[imu + i * 2..imu + i * 2 + 2].copy_from_slice(&v.to_le_bytes());
    }
    let touch = if ds4 { 35 } else { 33 };
    for (i, p) in frame.touch.into_iter().enumerate() {
        pack_point(p, &mut out[touch + 4 * i..]);
    }
    out
}

fn feedback(data: &[u8], ds4: bool) -> Option<OutputState47> {
    if ds4 {
        if data.len() < 9 || data[0] != 5 {
            return None;
        }
        let mut body = OutputState47::default();
        if data[1] & 1 != 0 {
            body.rumble(data[4], data[5]);
        }
        if data[1] & 2 != 0 {
            body.lightbar([data[6], data[7], data[8]]);
        }
        Some(body)
    } else if data.first() == Some(&2) {
        Some(OutputState47(data.get(1..48)?.try_into().ok()?))
    } else {
        None
    }
}

struct Features {
    pad: Pad,
    calibration: Option<[u8; 41]>,
    firmware: Option<[u8; 64]>,
}
impl Features {
    fn fill(&self, id: u8, out: &mut [u8]) -> usize {
        if self.pad == Pad::Xbox {
            return 0;
        }
        let ds4 = self.pad == Pad::Ds4;
        out[0] = id;
        match (ds4, id) {
            (true, 2) | (false, 5) => {
                if !ds4 && let Some(cal) = self.calibration {
                    out[..41].copy_from_slice(&cal);
                    return 41;
                }
                // Nominal 1024 deg/s, 16 counts per deg/s and 8192 counts/g.
                for (offset, value) in [
                    (7, 16384i16),
                    (9, -16384),
                    (11, 16384),
                    (13, -16384),
                    (15, 16384),
                    (17, -16384),
                    (19, 1024),
                    (21, 1024),
                    (23, 8192),
                    (25, -8192),
                    (27, 8192),
                    (29, -8192),
                    (31, 8192),
                    (33, -8192),
                ] {
                    out[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
                }
                if ds4 { 37 } else { 41 }
            }
            (false, 0x20) => {
                if let Some(fw) = self.firmware {
                    out[..64].copy_from_slice(&fw);
                } else {
                    out[24] = 1;
                    out[28] = 1;
                    out[44..46].copy_from_slice(&0x215_u16.to_le_bytes());
                }
                64
            }
            (true, 0xa3) => {
                out[35] = 1;
                out[41] = 1;
                49
            }
            (false, 9) | (true, 0x12) => {
                // Avoid hid-playstation's duplicate physical MAC rejection.
                let [lo, hi] = self.pad.identity().0.to_le_bytes();
                out[1..7].copy_from_slice(&[lo, hi, 0, 0x46, 0x44, 2]);
                if ds4 { 16 } else { 20 }
            }
            _ => 0,
        }
    }
}

pub struct Uhid {
    file: File,
    features: Features,
    motors: xbox::Motors,
}
impl Uhid {
    fn persona(device: &Device, ds4: bool, force_edge: bool) -> (Features, Vec<u8>) {
        let pad = if ds4 {
            Pad::Ds4
        } else if force_edge || device.id.model == ControllerModel::DualSenseEdge {
            Pad::Edge
        } else {
            Pad::Ds5
        };
        let synthetic =
            ds4 || (pad == Pad::Edge && device.id.model != ControllerModel::DualSenseEdge);
        let descriptor = if synthetic {
            pad.descriptor()
        } else {
            device.descriptor().unwrap_or_else(|| pad.descriptor())
        };
        let features = Features {
            pad,
            calibration: device.calibration,
            firmware: if synthetic {
                None
            } else {
                device.feature(0x20).ok()
            },
        };
        (features, descriptor)
    }

    pub fn create(device: &Device, ds4: bool, force_edge: bool) -> io::Result<Self> {
        let (features, descriptor) = Self::persona(device, ds4, force_edge);
        Self::open(open("/dev/uhid")?, features, &descriptor)
    }

    pub fn xbox() -> io::Result<Self> {
        Self::xbox_on(open("/dev/uhid")?)
    }

    pub(crate) fn xbox_on(file: File) -> io::Result<Self> {
        let features = Features {
            pad: Pad::Xbox,
            calibration: None,
            firmware: None,
        };
        Self::open(file, features, &XBOX_SERIES_BT_DESC)
    }

    fn open(mut file: File, features: Features, descriptor: &[u8]) -> io::Result<Self> {
        report(&mut file, &create_event(features.pad, descriptor))?;
        Ok(Self {
            file,
            features,
            motors: Default::default(),
        })
    }

    pub fn is_xbox(&self) -> bool {
        self.features.pad == Pad::Xbox
    }

    pub fn send_xbox(&mut self, x: Xbox360Output) -> io::Result<()> {
        self.send_report(&xbox::input(x))
    }
    pub fn send(&mut self, frame: &RawFrame) -> io::Result<()> {
        self.send_report(&input(frame, self.features.pad == Pad::Ds4))
    }

    fn send_report(&mut self, data: &[u8]) -> io::Result<()> {
        let mut event = [0; 70];
        put32(&mut event, 0, INPUT2);
        put16(&mut event, 4, data.len() as u16);
        event[6..6 + data.len()].copy_from_slice(data);
        report(&mut self.file, &event[..6 + data.len()])
    }

    fn output(&mut self, data: &[u8], now_us: u64) -> Option<OutputState47> {
        if self.is_xbox() {
            self.motors.update(data, now_us);
            None
        } else {
            feedback(data, self.features.pad == Pad::Ds4)
        }
    }

    pub fn xbox_state(&mut self, now_us: u64, strength: u8, paused: bool) -> OutputState47 {
        if paused {
            self.motors = Default::default();
            return OutputState47::default();
        }
        self.motors.state(now_us, strength)
    }
    /// Poll independently of input: the kernel requests features during probe.
    pub fn next(&mut self, now_us: u64) -> io::Result<Option<OutputState47>> {
        for _ in 0..32 {
            let mut event = [0; 4380];
            match self.file.read(&mut event) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
                Ok(_) => {}
            }
            let kind = u32::from_ne_bytes(event[..4].try_into().unwrap());
            match kind {
                OUTPUT => {
                    let len = get16(&event, 4100).min(4096);
                    if let Some(body) = self.output(&event[4..4 + len], now_us) {
                        return Ok(Some(body));
                    }
                }
                GET_REPORT | SET_REPORT => {
                    let mut reply = [0; 76];
                    reply[4..8].copy_from_slice(&event[4..8]);
                    if kind == GET_REPORT {
                        put32(&mut reply, 0, GET_REPLY);
                        let n = self.features.fill(event[8], &mut reply[12..]);
                        if n == 0 {
                            put16(&mut reply, 8, libc::EIO as u16);
                        }
                        put16(&mut reply, 10, n as u16);
                        report(&mut self.file, &reply[..12 + n])?;
                    } else {
                        put32(&mut reply, 0, SET_REPLY);
                        let n = get16(&event, 10).min(4096);
                        let body = self.output(&event[12..12 + n], now_us);
                        if body.is_none() && !self.is_xbox() {
                            put16(&mut reply, 8, libc::EIO as u16);
                        }
                        report(&mut self.file, &reply[..10])?;
                        if body.is_some() {
                            return Ok(body);
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(None)
    }
}
impl Drop for Uhid {
    fn drop(&mut self) {
        let _ = report(&mut self.file, &DESTROY.to_ne_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forced_edge_has_edge_identity_and_independent_special_buttons() {
        use proto::buttons::{FN_L, FN_R, LB, RB};
        let device = Device::simulated_usb(File::open("/dev/null").unwrap());
        let (features, desc) = Uhid::persona(&device, false, true);
        let event = create_event(features.pad, &desc);
        assert_eq!(
            &event[268..272],
            &u32::from(proto::DUALSENSE_EDGE_PID).to_ne_bytes()
        );
        assert_eq!(desc, Pad::Edge.descriptor());
        assert!(features.firmware.is_none());
        for (buttons, byte) in [(FN_L, 0x10), (FN_R, 0x20), (LB, 0x40), (RB, 0x80)] {
            let frame = RawFrame {
                buttons,
                ..Default::default()
            };
            assert_eq!(input(&frame, false)[10], byte);
        }
    }
    #[test]
    fn descriptors_cover_all_bits_and_probe_features() {
        for pad in [Pad::Ds4, Pad::Ds5, Pad::Edge, Pad::Xbox] {
            let desc = pad.descriptor();
            let event = create_event(pad, &desc);
            assert_eq!(get16(&event, 260), desc.len());
            assert_eq!(&event[280..], desc);
            let (mut id, mut size, mut count) = (0, 0, 0);
            let mut bits = [[0usize; 256]; 3];
            let mut items = desc.as_slice();
            while !items.is_empty() {
                let tag = items[0];
                let n = [0, 1, 2, 4][(tag & 3) as usize];
                let value = if n == 0 { 0 } else { usize::from(items[1]) };
                match tag {
                    0x85 => id = value,
                    0x75 => size = value,
                    0x95 => count = value,
                    0x81 => bits[0][id] += size * count,
                    0x91 => bits[1][id] += size * count,
                    0xb1 => bits[2][id] += size * count,
                    _ => {}
                }
                items = &items[1 + n..];
            }
            if pad == Pad::Xbox {
                assert_eq!(desc.len(), 283);
                assert_eq!(bits[0][1], 16 * 8);
                assert_eq!(bits[1][3], 8 * 8);
                assert_eq!(bits[2], [0; 256]);
                assert_eq!(&event[4..28], b"Xbox Wireless Controller");
                assert_eq!(&event[132..147], b"dualfusion/xbox");
                assert_eq!(&event[196..213], b"df:04:5e:0b:13:02");
                assert_eq!(get16(&event, 262), 5);
                for (offset, value) in [(264, 0x045eu32), (268, 0x0b13), (272, 0x050f)] {
                    assert_eq!(&event[offset..offset + 4], &value.to_ne_bytes());
                }
                continue;
            }
            assert_eq!(bits[0][1], 63 * 8);
            let ds4 = pad == Pad::Ds4;
            assert_eq!(
                bits[1][if ds4 { 5 } else { 2 }],
                if ds4 { 31 * 8 } else { 47 * 8 }
            );
            let features = Features {
                pad,
                calibration: None,
                firmware: None,
            };
            for id in if ds4 { [2, 0x12, 0xa3] } else { [5, 9, 0x20] } {
                let mut dst = [0; 64];
                let len = features.fill(id, &mut dst);
                assert_eq!(len, 1 + bits[2][id as usize] / 8);
                assert_eq!(dst[0], id);
                assert!(dst[1..len].iter().any(|b| *b != 0));
            }
        }
    }
    #[test]
    fn input_roundtrip_and_ds4_coordinates() {
        let frame = RawFrame {
            lx: 10,
            ly: 22,
            rx: 255,
            ry: 12,
            l2: 9,
            r2: 7,
            sequence: 45,
            buttons: 0xf70023,
            gyro: [-100, 0, 42],
            accel: [1, 2, 3],
            sensor_timestamp: 0xabcd1234,
            touch: [
                TouchPoint {
                    active: true,
                    id: 7,
                    x: 1919,
                    y: 942,
                },
                TouchPoint::default(),
            ],
            battery: proto::BatteryState {
                percent: 75,
                charging: true,
                full: false,
            },
            is_basic_bt: false,
        };
        assert_eq!(
            proto::parse_usb_input(&input(&frame, false)).unwrap(),
            frame
        );
        let unavailable = RawFrame {
            battery: Default::default(),
            ..frame
        };
        assert_eq!(
            proto::parse_usb_input(&input(&unavailable, false))
                .unwrap()
                .battery,
            unavailable.battery
        );
        let ds4 = input(&frame, true);
        assert_eq!(ds4[5..10], [0x21, 0, 183, 9, 7]);
        assert_eq!(ds4[13..15], (-100i16).to_le_bytes());
        assert_eq!(ds4[35..40], [7, 0x7f, 0xe7, 0x3a, 128]);
    }
    #[test]
    fn xbox_input_axes_hat_and_all_buttons() {
        let mut x = Xbox360Output::default();
        assert_eq!(
            xbox::input(x),
            [1, 0, 128, 0, 128, 0, 128, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        x.lx = i16::MIN;
        x.ly = i16::MAX;
        x.rx = i16::MAX;
        x.ry = i16::MIN;
        x.lt = 128;
        x.rt = 255;
        assert_eq!(
            xbox::input(x),
            [1, 0, 0, 0, 0, 255, 255, 255, 255, 2, 2, 255, 3, 0, 0, 0, 0]
        );
        for (hat, buttons) in [0, 1, 9, 8, 10, 2, 6, 4, 5].into_iter().enumerate() {
            x.buttons = buttons;
            assert_eq!(xbox::input(x)[13], hat as u8);
        }
        for (mask, hid) in [
            (0x1000, 1u16),
            (0x2000, 2),
            (0x4000, 8),
            (0x8000, 16),
            (0x100, 64),
            (0x200, 128),
            (0x20, 0x400),
            (0x10, 0x800),
            (0x400, 0x1000),
            (0x40, 0x2000),
            (0x80, 0x4000),
        ] {
            x.buttons = mask;
            assert_eq!(xbox::input(x)[14..16], hid.to_le_bytes());
        }
    }

    #[test]
    fn xbox_independent_clocks_repeat_stop_and_safety_limit() {
        let mut motors = xbox::Motors::default();
        let info = allocation_counter::measure(|| {
            motors.update(&[3, 15, 255, 50, 100, 20, 2, 1, 1], 100);
            let first = motors.state(100, 100);
            assert_eq!(first.0[2..4], [51, 255]);
            assert_eq!(
                (first.0[21], first.0[30], first.0[10], first.0[19]),
                (0x26, 40, 0x26, 28)
            );
            motors.update(&[3, 15, 0, 0, 0, 0, 0, 0], 101);
            motors.update(&[2, 15, 0, 0, 0, 0, 0, 0, 0], 101);
            assert_eq!(motors.state(101, 100), first);
            motors.update(&[3, 3, 0, 0, 50, 10, 1, 0, 0], 200);
            assert_eq!(motors.state(10_199, 100).0[2..4], [26, 128]);
            assert_eq!(motors.state(10_200, 100).0[2..4], [0, 0]);
            for (time, flags) in [
                (20_099, 12),
                (20_100, 0),
                (30_099, 0),
                (30_100, 12),
                (50_099, 12),
                (50_100, 0),
            ] {
                assert_eq!(motors.state(time, 100).0[0] & 12, flags);
            }
            for repeat in [0xdf, 0xe0, 0xff] {
                motors.update(&[3, 15, 100, 100, 100, 100, 10, 0, repeat], 60_000);
                motors.update(&[3, 8, 0, 0, 0, 0, 1, 0, 1], 60_001);
                motors.update(&[3, 4, 0, 100, 0, 0, 0, 0, 255], 60_002);
                assert_eq!(motors.state(60_002, 100).0[0] & 12, 0);
                assert_eq!(motors.state(10_059_999, 100).0[2..4], [255, 255]);
                assert_eq!(motors.state(10_060_000, 100).0[2..4], [0, 0]);
            }
        });
        assert_eq!(info.count_total, 0);
    }

    #[test]
    fn complete_feedback_body_survives() {
        let body = OutputState47(std::array::from_fn(|i| i as u8));
        let mut bytes = [0; 48];
        proto::write_usb_output_02(&body, &mut bytes);
        assert_eq!(feedback(&bytes, false), Some(body));
        assert_eq!(feedback(&bytes[..47], false), None);
        let ds4 = feedback(&[5, 3, 0, 0, 10, 20, 30, 40, 50], true).unwrap();
        assert_eq!(ds4.0[2..4], [10, 20]);
        assert_eq!(ds4.0[44..], [30, 40, 50]);
    }
}
