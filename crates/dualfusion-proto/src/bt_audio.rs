//! Pure BT pacer helpers. Keep one filter per channel across ticks and
//! pass the same wrapping packet counter to all BT report builders.

use crate::{OutputState47, finish_output};

/// Second-order Butterworth low-pass, 1150 Hz at 48 kHz.
#[derive(Clone, Copy, Debug, Default)]
pub struct BiquadLpf {
    z1: f64,
    z2: f64,
    previous: f64,
    dc_blocked: f64,
    error: f64,
}

impl BiquadLpf {
    /// Transposed direct form II. Coefficients from the bilinear transform
    /// with prewarping k = tan(pi * 1150/48000), Q = 1/sqrt(2).
    pub fn process(&mut self, sample: f64) -> f64 {
        const B0: f64 = 0.005112353311731382;
        const A1: f64 = -1.7877993495903648;
        const A2: f64 = 0.8082487628372902;
        let x = B0 * sample;
        let y = x + self.z1;
        self.z1 = 2.0 * x - A1 * y + self.z2;
        self.z2 = x - A2 * y;
        y
    }

    fn haptic_sample(&mut self, sample: i16) -> f64 {
        // First-order ~6 Hz high pass at 48 kHz, before the anti-alias filter.
        let x = f64::from(sample);
        self.dc_blocked = x - self.previous + 0.9992 * self.dc_blocked;
        self.previous = x;
        self.process(self.dc_blocked)
    }

    fn quantize(&mut self, filtered: f64) -> u8 {
        if filtered.abs() < 3.2768 {
            self.error = 0.0;
            return 0;
        }
        let target = (filtered / 32768.0).clamp(-1.0, 1.0) * 127.0 + self.error;
        let q = target.round_ties_even().clamp(-127.0, 127.0);
        self.error = (target - q) * 0.85;
        q as i8 as u8
    }
}

pub fn decimate_512_to_32_haptics(
    stereo_512: &[[i16; 2]; 512],
    lpf_l: &mut BiquadLpf,
    lpf_r: &mut BiquadLpf,
    out: &mut [u8; 64],
) {
    let (groups, _) = stereo_512.as_chunks::<16>();
    let (frames, _) = out.as_chunks_mut::<2>();
    for (chunk, pair) in groups.iter().zip(frames) {
        let mut filtered = [0.0; 2];
        for &[left, right] in chunk {
            filtered = [lpf_l.haptic_sample(left), lpf_r.haptic_sample(right)];
        }
        *pair = [lpf_l.quantize(filtered[0]), lpf_r.quantize(filtered[1])];
    }
}

/// Endpoint-aligned linear interpolation. The denominator is odd, so
/// rounding the signed weighted sum to nearest never encounters a tie.
pub fn resample_512_to_480_stereo(in_512: &[[i16; 2]; 512], out_480: &mut [[i16; 2]; 480]) {
    for (i, frame) in out_480.iter_mut().enumerate() {
        let pos = i * 511;
        let first = pos / 479;
        let fraction = (pos % 479) as i32;
        for (ch, sample) in frame.iter_mut().enumerate() {
            let a = i32::from(in_512[first][ch]);
            let b = i32::from(in_512[(first + 1).min(511)][ch]);
            let sum = a * (479 - fraction) + b * fraction;
            *sample = ((sum + sum.signum() * 239) / 479) as i16;
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BtAudioConfig {
    pub duplex_mic: bool,
    pub buffer_depth: u8,
}

impl Default for BtAudioConfig {
    fn default() -> Self {
        Self {
            duplex_mic: false,
            buffer_depth: 0x20,
        }
    }
}

fn header(out: &mut [u8], id: u8, seq: u8, config: BtAudioConfig) {
    out.fill(0);
    let mux = if config.duplex_mic { 0xff } else { 0xfe };
    out[..5].copy_from_slice(&[id, seq << 4, 0x91, 7, mux]);
    out[9] = config.buffer_depth;
    out[10] = seq;
}

fn write_haptics(dst: &mut [u8], haptics: &[u8; 64]) {
    dst[..2].copy_from_slice(&[0x92, 0x40]);
    dst[2..66].copy_from_slice(haptics);
}

/// None matches DualFusion BuildReport32 exactly. PROTOCOL §5 also
/// requests inline state. Only a compact (47, not 63 byte) state TLV
/// fits the remaining space; firmware support for this is unverified.
pub fn write_bt_report_32(
    seq: u8,
    config: BtAudioConfig,
    haptics: &[u8; 64],
    state: Option<&OutputState47>,
    out: &mut [u8; 142],
) {
    header(out, 0x32, seq, config);
    write_haptics(&mut out[11..], haptics);
    if let Some(state) = state {
        out[77..79].copy_from_slice(&[0x90, 47]);
        out[79..126].copy_from_slice(&state.0);
    }
    finish_output(out);
}

/// Coalesced haptics + state (DualFusion BuildReport33WithState).
/// The state TLV is 63 bytes; its reserved tail and packet padding are zero.
pub fn write_bt_report_33(
    seq: u8,
    config: BtAudioConfig,
    haptics: &[u8; 64],
    state: &OutputState47,
    out: &mut [u8; 206],
) {
    header(out, 0x33, seq, config);
    out[11..13].copy_from_slice(&[0x90, 63]);
    out[13..60].copy_from_slice(&state.0);
    write_haptics(&mut out[76..], haptics);
    finish_output(out);
}

pub fn write_bt_report_36(
    seq: u8,
    config: BtAudioConfig,
    haptics: &[u8; 64],
    opus: &[u8; 200],
    headset: bool,
    state: Option<&OutputState47>,
    out: &mut [u8; 398],
) {
    header(out, 0x36, seq, config);
    out[5..10].fill(config.buffer_depth.max(0x50));
    let offset = if let Some(state) = state {
        out[11..13].copy_from_slice(&[0x90, 63]);
        out[13..60].copy_from_slice(&state.0);
        76 // remainder of the 63-byte state is reserved
    } else {
        11
    };
    write_haptics(&mut out[offset..], haptics);
    let audio = &mut out[offset + 66..];
    audio[0] = if headset { 0x96 } else { 0x93 };
    audio[1] = 200;
    audio[2..202].copy_from_slice(opus);
    finish_output(out);
}

/// Borrow the Opus packet including its D4 TOC but not the CRC. This is
/// a demux helper, not a checksum verifier. The tag alone could also be LY.
pub fn extract_bt_mic_d4_subpacket(bt_in: &[u8]) -> Option<&[u8]> {
    if bt_in.len() < 16 || bt_in[0] != 0x31 || bt_in[3] != 0xd4 {
        return None;
    }
    if bt_in[1] & 15 == 1 && bt_in[4..6] != [0xff, 0xfe] {
        return None;
    }
    Some(&bt_in[3..bt_in.len() - 4])
}
