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
                out[..4].copy_from_slice(&[2, start_pos, end_pos, force]);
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
                encode_zones(out, 0x22, strengths);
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
        self.0[44..].copy_from_slice(&rgb);
        self
    }

    pub fn release_lightbar(&mut self) -> &mut Self {
        self.0[1] = (self.0[1] & !4) | 8;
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
        if state.0[0] & 3 != 0 {
            for motor in &mut state.0[2..4] {
                *motor = (u16::from(*motor) * u16::from(rumble_pct.min(100)) / 100) as u8;
            }
        }
        state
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
    let b = &mut state.0;
    if voice_coil_active {
        if b[2] == 0 && b[3] == 0 {
            b[0] &= !3;
        }
        b[0] &= !0xf0;
        b[1] |= 0x40;
        b[36] = 0;
    }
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
    let b = &mut state.0;
    if overrides.rumble && b[0] & 3 != 0 {
        b[0] &= !3;
        b[2..4].fill(0);
    }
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
