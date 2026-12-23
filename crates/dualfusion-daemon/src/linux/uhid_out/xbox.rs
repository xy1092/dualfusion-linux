//! Xbox Series X|S Bluetooth reports (0005:045E:0B13).
use dualfusion_core::Xbox360Output;
use dualfusion_proto::{AdaptiveTriggerEffect, OutputState47};

pub(super) const XBOX_SERIES_BT_DESC: [u8; 283] = [
    0x05, 0x01, 0x09, 0x05, 0xa1, 0x01, 0x85, 0x01, 0x09, 0x01, 0xa1, 0x00, 0x09, 0x30, 0x09, 0x31,
    0x15, 0x00, 0x27, 0xff, 0xff, 0x00, 0x00, 0x95, 0x02, 0x75, 0x10, 0x81, 0x02, 0xc0, 0x09, 0x01,
    0xa1, 0x00, 0x09, 0x32, 0x09, 0x35, 0x15, 0x00, 0x27, 0xff, 0xff, 0x00, 0x00, 0x95, 0x02, 0x75,
    0x10, 0x81, 0x02, 0xc0, 0x05, 0x02, 0x09, 0xc5, 0x15, 0x00, 0x26, 0xff, 0x03, 0x95, 0x01, 0x75,
    0x0a, 0x81, 0x02, 0x15, 0x00, 0x25, 0x00, 0x75, 0x06, 0x95, 0x01, 0x81, 0x03, 0x05, 0x02, 0x09,
    0xc4, 0x15, 0x00, 0x26, 0xff, 0x03, 0x95, 0x01, 0x75, 0x0a, 0x81, 0x02, 0x15, 0x00, 0x25, 0x00,
    0x75, 0x06, 0x95, 0x01, 0x81, 0x03, 0x05, 0x01, 0x09, 0x39, 0x15, 0x01, 0x25, 0x08, 0x35, 0x00,
    0x46, 0x3b, 0x01, 0x66, 0x14, 0x00, 0x75, 0x04, 0x95, 0x01, 0x81, 0x42, 0x75, 0x04, 0x95, 0x01,
    0x15, 0x00, 0x25, 0x00, 0x35, 0x00, 0x45, 0x00, 0x65, 0x00, 0x81, 0x03, 0x05, 0x09, 0x19, 0x01,
    0x29, 0x0f, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x0f, 0x81, 0x02, 0x15, 0x00, 0x25, 0x00,
    0x75, 0x01, 0x95, 0x01, 0x81, 0x03, 0x05, 0x0c, 0x0a, 0xb2, 0x00, 0x15, 0x00, 0x25, 0x01, 0x95,
    0x01, 0x75, 0x01, 0x81, 0x02, 0x15, 0x00, 0x25, 0x00, 0x75, 0x07, 0x95, 0x01, 0x81, 0x03, 0x05,
    0x0f, 0x09, 0x21, 0x85, 0x03, 0xa1, 0x02, 0x09, 0x97, 0x15, 0x00, 0x25, 0x01, 0x75, 0x04, 0x95,
    0x01, 0x91, 0x02, 0x15, 0x00, 0x25, 0x00, 0x75, 0x04, 0x95, 0x01, 0x91, 0x03, 0x09, 0x70, 0x15,
    0x00, 0x25, 0x64, 0x75, 0x08, 0x95, 0x04, 0x91, 0x02, 0x09, 0x50, 0x66, 0x01, 0x10, 0x55, 0x0e,
    0x15, 0x00, 0x26, 0xff, 0x00, 0x75, 0x08, 0x95, 0x01, 0x91, 0x02, 0x09, 0xa7, 0x15, 0x00, 0x26,
    0xff, 0x00, 0x75, 0x08, 0x95, 0x01, 0x91, 0x02, 0x65, 0x00, 0x55, 0x00, 0x09, 0x7c, 0x15, 0x00,
    0x26, 0xff, 0x00, 0x75, 0x08, 0x95, 0x01, 0x91, 0x02, 0xc0, 0xc0,
];

pub(super) fn input(x: Xbox360Output) -> [u8; 17] {
    let axis = |v: i16| (i32::from(v) + 32768) as u16;
    // XInput is up-positive. Preserve both full-scale endpoints and exact center.
    let y = |v: i16| {
        if v == i16::MAX {
            0
        } else {
            axis(v.saturating_neg())
        }
    };
    let trigger = |v: u8| ((u32::from(v) * 1023 + 127) / 255) as u16;
    let mut out = [0; 17];
    out[0] = 1;
    for (dst, value) in out[1..13].as_chunks_mut::<2>().0.iter_mut().zip([
        axis(x.lx),
        y(x.ly),
        axis(x.rx),
        y(x.ry),
        trigger(x.lt),
        trigger(x.rt),
    ]) {
        *dst = value.to_le_bytes();
    }
    out[13] = match x.buttons & 15 {
        1 => 1,
        9 => 2,
        8 => 3,
        10 => 4,
        2 => 5,
        6 => 6,
        4 => 7,
        5 => 8,
        _ => 0,
    };
    let mut buttons = 0u16;
    for (mask, bit) in [
        (0x1000, 0),
        (0x2000, 1),
        (0x4000, 3),
        (0x8000, 4), // A B X Y
        (0x0100, 6),
        (0x0200, 7), // shoulders
        (0x0020, 10),
        (0x0010, 11),
        (0x0400, 12), // Back Start Guide
        (0x0040, 13),
        (0x0080, 14), // stick clicks
    ] {
        if x.buttons & mask != 0 {
            buttons |= 1 << bit;
        }
    }
    out[14..16].copy_from_slice(&buttons.to_le_bytes());
    out
}

#[derive(Clone, Copy, Default)]
struct Motor {
    level: u8,
    start: u64,
    on: u64,
    period: u64,
    total: u64,
}

impl Motor {
    fn at(self, now_us: u64) -> u8 {
        let elapsed = now_us.saturating_sub(self.start);
        if elapsed >= self.total || elapsed % self.period >= self.on {
            0
        } else {
            self.level
        }
    }
}

/// LT, RT, strong left grip, weak right grip. Each can have its own clock.
#[derive(Default)]
pub(super) struct Motors([Motor; 4]);

impl Motors {
    pub(super) fn update(&mut self, data: &[u8], now_us: u64) {
        let &[3, enable, lt, rt, strong, weak, duration, delay, repeat, ..] = data else {
            return;
        };
        let on = u64::from(duration) * 10_000;
        let off = u64::from(delay) * 10_000;
        let period = on + off;
        let total = if repeat >= 0xe0 {
            10_000_000
        } else {
            ((u64::from(repeat) + 1) * period - off).min(10_000_000)
        };
        for (i, level) in [lt, rt, strong, weak].into_iter().enumerate() {
            if enable & (8 >> i) != 0 {
                self.0[i] = if level == 0 || on == 0 {
                    Motor::default()
                } else {
                    Motor {
                        level: level.min(100),
                        start: now_us,
                        on,
                        period,
                        total,
                    }
                };
            }
        }
    }

    pub(super) fn state(&self, now_us: u64, strength: u8) -> OutputState47 {
        let [lt, rt, strong, weak] = self.0.map(|m| m.at(now_us));
        let grip = |v: u8| ((u16::from(v) * 255 + 50) / 100) as u8;
        let scale = |v: u8| u16::from(v) * u16::from(strength.min(100)) / 100;
        let mut out = OutputState47::default();
        out.rumble(grip(weak), grip(strong));
        if let Some(effect) = impulse_effect(scale(lt)) {
            out.left_trigger(effect);
        }
        if let Some(effect) = impulse_effect(scale(rt)) {
            out.right_trigger(effect);
        }
        out
    }
}

fn impulse_effect(level: u16) -> Option<AdaptiveTriggerEffect> {
    if level <= 2 {
        return None;
    }
    let amplitude = (((12 + level * 88 / 100) * 8 + 50) / 100).clamp(1, 8) as u8;
    // Full travel (start position zero), using the DualSense 0x26 zoned
    // vibration command. The legacy Vibration variant encodes 0x06.
    Some(AdaptiveTriggerEffect::MultiVibration {
        amplitudes: [amplitude; 10],
        frequency_hz: (16 + level * 24 / 100).clamp(16, 40) as u8,
    })
}
