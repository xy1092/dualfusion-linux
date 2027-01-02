//! Stick coordinates use device orientation: right and down are positive.
use serde::{Deserialize, Serialize};

pub type Stick = [f32; 2];

pub fn normalize(x: u8, y: u8) -> Stick {
    [x, y].map(|v| (f32::from(v) - 128.0) / if v < 128 { 128.0 } else { 127.0 })
}

pub fn to_bytes(stick: Stick) -> [u8; 2] {
    stick.map(|v| (128.0 + v * if v < 0.0 { 128.0 } else { 127.0 }).round() as u8)
}

pub(crate) fn angle_delta(angle: f32, previous: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (angle - previous + PI).rem_euclid(TAU) - PI
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Curve {
    #[default]
    Linear,
    Precision,
    Dynamic,
    Aggressive,
    Custom(f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StickConfig {
    pub deadzone: f32,
    pub outer_deadzone: f32,
    pub anti_deadzone: f32,
    pub curve: Curve,
    pub invert_x: bool,
    pub invert_y: bool,
}

impl Default for StickConfig {
    fn default() -> Self {
        Self {
            deadzone: 0.08,
            outer_deadzone: 0.0,
            anti_deadzone: 0.0,
            curve: Curve::Linear,
            invert_x: false,
            invert_y: false,
        }
    }
}

impl StickConfig {
    pub fn apply(&self, [x, y]: Stick) -> Stick {
        let radius = x.hypot(y);
        let inner = self.deadzone.clamp(0.0, 0.5);
        if radius <= inner {
            return [0.0; 2];
        }
        let outer = 1.0 - self.outer_deadzone.clamp(0.0, 0.49);
        let t = ((radius - inner) / (outer - inner)).min(1.0);
        let curved = match self.curve {
            Curve::Linear => t,
            Curve::Precision => t * t,
            Curve::Dynamic => t * t * (3.0 - 2.0 * t),
            Curve::Aggressive => t.sqrt(),
            Curve::Custom(exponent) => t.powf(exponent.clamp(0.1, 8.0)),
        };
        // Fade in the anti-deadzone floor over the first 5% to avoid a step.
        let boost = self.anti_deadzone.clamp(0.0, 1.0) * (t * 20.0).min(1.0);
        let scale = (boost + (1.0 - boost) * curved) / radius;
        [
            if self.invert_x { -x } else { x },
            if self.invert_y { -y } else { y },
        ]
        .map(|v| v * scale)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TriggerConfig {
    pub deadzone: u8,
    /// Absolute actuation threshold after deadzone adjustment.
    pub hair_trigger: Option<u8>,
    /// Minimum travel to release from a peak or re-arm from a trough.
    pub rapid_trigger: Option<u8>,
}

#[derive(Default)]
pub struct TriggerState {
    peak_or_trough: u8,
    down: bool,
}

impl TriggerState {
    pub fn apply(&mut self, config: TriggerConfig, raw: u8) -> u8 {
        let zone = config.deadzone.min(254);
        let value = (u16::from(raw.saturating_sub(zone)) * 255 / u16::from(255 - zone)) as u8;
        if let Some(travel) = config.rapid_trigger {
            let travel = travel.max(1);
            if self.down {
                self.peak_or_trough = self.peak_or_trough.max(value);
                if value == 0 || self.peak_or_trough - value >= travel {
                    self.down = false;
                    self.peak_or_trough = value;
                }
            } else {
                self.peak_or_trough = self.peak_or_trough.min(value);
                if value - self.peak_or_trough >= travel
                    && value >= config.hair_trigger.unwrap_or(1)
                {
                    self.down = true;
                    self.peak_or_trough = value;
                }
            }
            u8::from(self.down) * 255
        } else if let Some(threshold) = config.hair_trigger {
            u8::from(value >= threshold.max(1)) * 255
        } else {
            value
        }
    }
}
