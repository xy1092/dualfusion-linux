//! Allocation-free DualSense codecs. Wire formats: docs/PROTOCOL.md and
//! __KEEP_AKIR1N_DUALFLUX_REF__ (MIT). Callers own buffers, DSP history and BT sequencing.
#![forbid(unsafe_code)]

pub mod bt_audio;
mod input;
mod output;

#[cfg(test)]
mod tests;

pub use input::*;
pub use output::*;

pub const SONY_VID: u16 = 0x054c;
pub const DUALSENSE_PID: u16 = 0x0ce6;
pub const DUALSENSE_EDGE_PID: u16 = 0x0df2;
pub const DS4_V2_PID: u16 = 0x09cc;
pub const MICROSOFT_VID: u16 = 0x045e;
pub const XBOX360_PID: u16 = 0x028e;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControllerModel {
    DualSense,
    DualSenseEdge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    Usb,
    Bluetooth,
}

pub const BT_INPUT: u8 = 0xa1;
pub const BT_OUTPUT: u8 = 0xa2;
pub const BT_FEATURE: u8 = 0xa3;

const CRC_TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < table.len() {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = (crc >> 1) ^ if crc & 1 != 0 { 0xedb8_8320 } else { 0 };
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
};

/// IEEE CRC32 over the HID transaction byte followed by the logical report
/// (excluding the checksum itself).
pub fn crc32_bt(seed: u8, data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in std::iter::once(seed).chain(data.iter().copied()) {
        crc = (crc >> 8) ^ CRC_TABLE[((crc as u8) ^ byte) as usize];
    }
    !crc
}

fn finish_output(report: &mut [u8]) {
    let (payload, trailer) = report.split_at_mut(report.len() - 4);
    trailer.copy_from_slice(&crc32_bt(BT_OUTPUT, payload).to_le_bytes());
}
