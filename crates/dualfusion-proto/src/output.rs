use crate::finish_output;

/// Simple effects take raw byte parameters. For zoned effects, 0 disables
/// a zone, and 1..=8 select increasing strengths (higher values saturate).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptiveTriggerEffect {
    Off,
    Feedback {
        start_pos: u8,
        force: u8,
    },
    Weapon {
        start_pos: u8,
        end_pos: u8,
        force: u8,
    },
    Bow {
        start_zone: u8,
        end_zone: u8,
        force: u8,
        snap: u8,
    },
    Vibration {
        frequency_hz: u8,
        amplitude: u8,
        start_pos: u8,
    },
    MultiFeedback {
        strengths: [u8; 10],
    },
    /// Linear ramp over inclusive zones 0..=9. Invalid spans release the trigger.
    SlopeFeedback {
        start_pos: u8,
        end_pos: u8,
        start_force: u8,
        end_force: u8,
    },
    MultiVibration {
        amplitudes: [u8; 10],
        frequency_hz: u8,
    },
    Raw([u8; 11]),
}

impl AdaptiveTriggerEffect {
    pub fn encode(&self, out: &mut [u8; 11]) {
        out.fill(0);
        match *self {
            Self::Off => out[0] = 5,
            Self::Feedback { start_pos, force } => out[..3].copy_from_slice(&[1, start_pos, force]),
            Self::Weapon {
                start_pos,
                end_pos,
                force,
            } => {
                encode_pair(out, 0x25, start_pos, end_pos, force.min(7));
            }
            Self::Bow {
                start_zone,
                end_zone,
                force,
                snap,
            } => {
                encode_pair(
                    out,
                    0x22,
                    start_zone,
                    end_zone,
                    force.min(7) | (snap.min(7) << 3),
                );
            }
            Self::Vibration {
                frequency_hz,
                amplitude,
                start_pos,
            } => {
                out[..4].copy_from_slice(&[6, frequency_hz, amplitude, start_pos]);
            }
            Self::MultiFeedback { strengths } => encode_zones(out, 0x21, strengths),
            Self::SlopeFeedback {
                start_pos,
                end_pos,
                start_force,
                end_force,
            } => {
                if start_pos >= end_pos || end_pos >= 10 {
                    out[0] = 5;
                    return;
                }
                let mut strengths = [0; 10];
                let width = end_pos - start_pos;
                for zone in start_pos..=end_pos {
                    let weighted = start_force.min(8) * (end_pos - zone)
                        + end_force.min(8) * (zone - start_pos);
                    strengths[zone as usize] = (weighted + width / 2) / width;
                }
                encode_zones(out, 0x21, strengths);
            }
            Self::MultiVibration {
                amplitudes,
                frequency_hz,
            } => {
                encode_zones(out, 0x26, amplitudes);
                out[9] = frequency_hz;
            }
            Self::Raw(bytes) => *out = bytes,
        }
    }
}

// Pair effects use raw three-bit force fields, unlike the multi-zone API.
fn encode_pair(out: &mut [u8; 11], mode: u8, start: u8, end: u8, strength: u8) {
    if start >= end || end > 8 || (mode == 0x25 && start < 2) {
        out[0] = 5;
        return;
    }
    out[0] = mode;
    out[1..3].copy_from_slice(&((1u16 << start) | (1 << end)).to_le_bytes());
    out[3] = strength;
}

fn encode_zones(out: &mut [u8; 11], mode: u8, strengths: [u8; 10]) {
    let mut mask = 0u16;
    let mut forces = 0u32;
    for (zone, strength) in strengths.into_iter().enumerate() {
        if strength != 0 {
            mask |= 1 << zone;
            forces |= u32::from(strength.min(8) - 1) << (zone * 3);
        }
    }
    out[0] = mode;
    out[1..3].copy_from_slice(&mask.to_le_bytes());
    out[3..7].copy_from_slice(&forces.to_le_bytes());
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MicLed {
    Off = 0,
    Solid = 1,
    Pulse = 2,
}

/// Common USB/BT body without a report ID. Public bytes permit lossless
/// forwarding of fields not owned by DualFusion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputState47(pub [u8; 47]);

impl Default for OutputState47 {
    fn default() -> Self {
        Self([0; 47])
    }
}

impl OutputState47 {
    pub fn rumble(&mut self, right: u8, left: u8) -> &mut Self {
        self.0[38] &= !4;
        self.0[0] |= 3;
        self.0[2] = right;
        self.0[3] = left;
        self
    }

    pub fn right_trigger(&mut self, effect: AdaptiveTriggerEffect) -> &mut Self {
        self.0[0] |= 4;
        effect.encode((&mut self.0[10..21]).try_into().unwrap());
        self
    }

    pub fn left_trigger(&mut self, effect: AdaptiveTriggerEffect) -> &mut Self {
        self.0[0] |= 8;
        effect.encode((&mut self.0[21..32]).try_into().unwrap());
        self
    }

    pub fn lightbar(&mut self, rgb: [u8; 3]) -> &mut Self {
        self.0[1] = (self.0[1] & !8) | 4;
        self.0[38] |= 2;
        self.0[41] = 2; // End the firmware's startup animation.
        self.0[44..].copy_from_slice(&rgb);
        self
    }

    pub fn release_lightbar(&mut self) -> &mut Self {
        self.0[1] = (self.0[1] & !4) | 8;
        self.0[38] &= !2;
        self.0[41] = 0;
        self
    }

    pub fn player_leds(&mut self, mask: u8) -> &mut Self {
        self.0[1] |= 0x10;
        self.0[43] = mask;
        self
    }

    pub fn mic_led(&mut self, led: MicLed) -> &mut Self {
        self.0[1] |= 1;
        self.0[8] = led as u8;
        self
    }

    fn from_game(body: &[u8], rumble_pct: u8) -> Self {
        let mut state = Self::default();
        let n = body.len().min(47);
        state.0[..n].copy_from_slice(&body[..n]);
        state.scale_rumble(rumble_pct);
        state
    }

    pub fn has_rumble(&self) -> bool {
        self.0[0] & 3 != 0 || self.0[38] & 4 != 0
    }

    pub fn scale_rumble(&mut self, percent: u8) {
        if self.has_rumble() {
            for motor in &mut self.0[2..4] {
                *motor = (u16::from(*motor) * u16::from(percent.min(100)) / 100) as u8;
            }
        }
    }

    pub fn suppress_rumble(&mut self) {
        self.0[0] &= !3;
        self.0[38] &= !4;
        self.0[2..4].fill(0);
    }

    pub fn restore_pcm(&mut self) {
        self.suppress_rumble();
        self.0[1] |= 0x40;
        self.0[36] = 0;
    }

    // Only valid fields supersede older updates. In particular, a lightbar-only
    // report must not clear a trigger update delivered earlier in this tick.
    pub fn merge(&mut self, new: Self) {
        let motors = new.has_rumble();
        let a = &mut self.0;
        let b = new.0;
        for (flag, mask, range) in [
            (0, 4, 10..21),
            (0, 8, 21..32),
            (0, 16, 4..5),
            (0, 32, 5..6),
            (0, 64, 6..7),
            (0, 128, 7..8),
            (1, 1, 8..9),
            (1, 2, 9..10),
            (1, 4, 44..47),
            (1, 16, 43..44),
            (1, 64, 36..37),
            (1, 128, 37..38),
            (38, 2, 41..43),
        ] {
            if b[flag] & mask != 0 {
                a[range.clone()].copy_from_slice(&b[range]);
            }
        }
        if motors {
            a[0] &= !3;
            a[38] &= !4;
            a[2..4].copy_from_slice(&b[2..4]);
        }
        if b[1] & 12 != 0 {
            a[1] &= !12;
            // A queued release must also retire any pending RGB setup.
            if b[1] & 8 != 0 {
                a[38] &= !2;
            }
        }
        for i in [0, 1, 38] {
            a[i] |= b[i];
        }
    }
}

/// Input excludes the USB report ID. As in DualFusion, short bodies are
/// zero-extended. preserve_mic keeps the duplex DSP running (clears mute).
pub fn prepare_bt_passthrough_body47(
    body: &[u8],
    rumble_pct: u8,
    voice_coil_active: bool,
    preserve_mic: bool,
) -> OutputState47 {
    let mut state = OutputState47::from_game(body, rumble_pct);
    if voice_coil_active {
        state.restore_pcm();
        state.0[0] &= !0xf0;
    }
    let b = &mut state.0;
    if preserve_mic && b[1] & 2 != 0 {
        b[9] &= !0x10;
    }
    state
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UsbOverrides {
    pub triggers: bool,
    pub lightbar: bool,
    pub rumble: bool,
    pub mic_led: bool,
}

/// Suppress game-owned flags for overridden fields. The caller may then
/// apply local effects using the builder. None means no valid update remains
/// (or fewer than four bytes of game state were supplied).
pub fn prepare_usb_passthrough_body47(
    body: &[u8],
    rumble_pct: u8,
    overrides: UsbOverrides,
) -> Option<OutputState47> {
    if body.len() < 4 {
        return None;
    }
    let mut state = OutputState47::from_game(body, rumble_pct);
    if overrides.rumble && state.has_rumble() {
        state.suppress_rumble();
    }
    let b = &mut state.0;
    if overrides.triggers {
        b[0] &= !0x0c;
    }
    if overrides.lightbar {
        b[1] &= !0x0c;
    }
    if overrides.mic_led {
        b[1] &= !1;
    }
    (b[0] | b[1] | b[38] != 0).then_some(state)
}

pub fn write_usb_output_02(state: &OutputState47, out: &mut [u8; 48]) {
    out[0] = 2;
    out[1..].copy_from_slice(&state.0);
}

pub fn write_bt_output_31(seq: u8, state: &OutputState47, out: &mut [u8; 78]) {
    out[..3].copy_from_slice(&[0x31, seq << 4, 0x10]);
    out[3..50].copy_from_slice(&state.0);
    out[50..74].fill(0);
    finish_output(out);
}
