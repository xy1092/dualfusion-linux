use crate::{BT_INPUT, bt_audio::extract_bt_mic_d4_subpacket, crc32_bt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtoError {
    InvalidLength,
    InvalidReportId,
    NotGamepad,
    InvalidCrc,
}

/// The low nibble expands the hat to independent cardinal directions.
/// Remaining buttons retain their positions in the three wire bytes.
pub mod buttons {
    pub const UP: u32 = 1;
    pub const RIGHT: u32 = 1 << 1;
    pub const DOWN: u32 = 1 << 2;
    pub const LEFT: u32 = 1 << 3;
    pub const SQUARE: u32 = 1 << 4;
    pub const CROSS: u32 = 1 << 5;
    pub const CIRCLE: u32 = 1 << 6;
    pub const TRIANGLE: u32 = 1 << 7;
    pub const L1: u32 = 1 << 8;
    pub const R1: u32 = 1 << 9;
    pub const L2: u32 = 1 << 10;
    pub const R2: u32 = 1 << 11;
    pub const CREATE: u32 = 1 << 12;
    pub const OPTIONS: u32 = 1 << 13;
    pub const L3: u32 = 1 << 14;
    pub const R3: u32 = 1 << 15;
    pub const PS: u32 = 1 << 16;
    pub const TOUCH_CLICK: u32 = 1 << 17;
    pub const MUTE: u32 = 1 << 18;
    pub const FN_L: u32 = 1 << 20;
    pub const FN_R: u32 = 1 << 21;
    pub const LB: u32 = 1 << 22;
    pub const RB: u32 = 1 << 23;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TouchPoint {
    pub active: bool,
    pub id: u8,
    pub x: u16,
    pub y: u16,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BatteryState {
    /// Zero denotes unavailable (valid buckets start at 5%).
    pub percent: u8,
    pub charging: bool,
    pub full: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RawFrame {
    pub lx: u8,
    pub ly: u8,
    pub rx: u8,
    pub ry: u8,
    pub l2: u8,
    pub r2: u8,
    pub sequence: u8,
    pub buttons: u32,
    pub gyro: [i16; 3],
    pub accel: [i16; 3],
    pub sensor_timestamp: u32,
    pub touch: [TouchPoint; 2],
    pub battery: BatteryState,
    /// Motion, touch and battery are absent (defaulted) in basic mode.
    pub is_basic_bt: bool,
}

fn buttons(face: u8, shoulders: u8, special: u8) -> u32 {
    use buttons::*;
    let hat = match face & 15 {
        0 => UP,
        1 => UP | RIGHT,
        2 => RIGHT,
        3 => RIGHT | DOWN,
        4 => DOWN,
        5 => DOWN | LEFT,
        6 => LEFT,
        7 => LEFT | UP,
        _ => 0,
    };
    hat | u32::from_le_bytes([face & 0xf0, shoulders, special & 0xf7, 0])
}

fn touch(data: &[u8]) -> TouchPoint {
    let x = u16::from_le_bytes([data[1], data[2] & 15]);
    let y = u16::from_le_bytes([data[2], data[3]]) >> 4;
    TouchPoint {
        active: data[0] & 0x80 == 0 && x < 1920 && y < 1080,
        id: data[0] & 0x7f,
        x,
        y,
    }
}

fn axes(data: &[u8]) -> [i16; 3] {
    std::array::from_fn(|i| i16::from_le_bytes([data[2 * i], data[2 * i + 1]]))
}

// Both callers have already checked the complete report length.
fn full(b: &[u8]) -> RawFrame {
    let status = b[52] >> 4;
    RawFrame {
        lx: b[0],
        ly: b[1],
        rx: b[2],
        ry: b[3],
        l2: b[4],
        r2: b[5],
        sequence: b[6],
        buttons: buttons(b[7], b[8], b[9]),
        gyro: axes(&b[15..21]),
        accel: axes(&b[21..27]),
        sensor_timestamp: u32::from_le_bytes([b[27], b[28], b[29], b[30]]),
        touch: [touch(&b[32..36]), touch(&b[36..40])],
        battery: BatteryState {
            percent: match status {
                0 | 1 => ((b[52] & 15) * 10 + 5).min(100),
                2 => 100,
                _ => 0,
            },
            charging: status == 1,
            full: status == 2,
        },
        is_basic_bt: false,
    }
}

pub fn parse_usb_input(report: &[u8]) -> Result<RawFrame, ProtoError> {
    if report.len() != 64 {
        return Err(ProtoError::InvalidLength);
    }
    if report[0] != 1 {
        return Err(ProtoError::InvalidReportId);
    }
    Ok(full(&report[1..]))
}

/// Full BT reports are checked by default. Basic reports have no CRC.
pub fn parse_bt_input(report: &[u8]) -> Result<RawFrame, ProtoError> {
    parse_bt_input_with_crc(report, true)
}

pub fn parse_bt_input_with_crc(report: &[u8], check_crc: bool) -> Result<RawFrame, ProtoError> {
    parse_bt(report, check_crc, true)
}

/// Without duplex, a normal full-input tag takes precedence over ambiguous
/// LY=D4, RX=FF, RY=FE. Dedicated microphone tags never count as input.
pub fn parse_bt_gamepad(report: &[u8], duplex: bool) -> Result<RawFrame, ProtoError> {
    parse_bt(report, true, duplex)
}

fn parse_bt(report: &[u8], check_crc: bool, duplex: bool) -> Result<RawFrame, ProtoError> {
    match report.first() {
        Some(1) if report.len() == 10 => Ok(RawFrame {
            lx: report[1],
            ly: report[2],
            rx: report[3],
            ry: report[4],
            buttons: buttons(report[5], report[6], report[7] & 3),
            sequence: report[7] >> 2, // counter, NOT mute/Edge buttons
            l2: report[8],
            r2: report[9],
            is_basic_bt: true,
            ..RawFrame::default()
        }),
        Some(0x31) if report.len() == 78 => {
            let tag = report[1] & 15;
            if tag > 1 || ((duplex || tag != 1) && extract_bt_mic_d4_subpacket(report).is_some()) {
                return Err(ProtoError::NotGamepad);
            }
            if check_crc && crc32_bt(BT_INPUT, &report[..74]).to_le_bytes() != report[74..] {
                return Err(ProtoError::InvalidCrc);
            }
            Ok(full(&report[2..]))
        }
        Some(1 | 0x31) | None => Err(ProtoError::InvalidLength),
        _ => Err(ProtoError::InvalidReportId),
    }
}
