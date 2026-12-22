use crate::{
    RawFrame,
    axes::{Stick, angle_delta},
};
use dualfusion_proto::buttons;
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GyroMode {
    #[default]
    Off,
    RightStick,
    Mouse,
    FlickStick,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Activation {
    #[default]
    Always,
    HoldL2,
    HoldR2,
    HoldTouch,
    HoldTouchLeft,
    HoldTouchRight,
    ToggleMute,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GyroTriggerMode {
    #[default]
    Hold,
    Suppress,
    Toggle,
    Always,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GyroConfig {
    pub mode: GyroMode,
    pub activation: Activation,
    pub trigger_mode: GyroTriggerMode,
    /// Output units per bias-corrected sensor count per second.
    pub sensitivity: f32,
    /// One-pole smoothing time constant in milliseconds; zero bypasses.
    pub smoothing_ms: f32,
    pub deadzone: f32,
    pub bias: [f32; 3],
    pub flick_time_ms: u16,
    pub pixels_per_degree: f32,
}
impl Default for GyroConfig {
    fn default() -> Self {
        Self {
            mode: GyroMode::Off,
            activation: Activation::Always,
            trigger_mode: GyroTriggerMode::Hold,
            sensitivity: 1.0,
            smoothing_ms: 8.0,
            deadzone: 0.0,
            bias: [0.0; 3],
            flick_time_ms: 100,
            pixels_per_degree: 1.0,
        }
    }
}

/// Feed stationary samples only; the control plane stores the resulting bias.
#[derive(Default)]
pub struct GyroCalibration {
    counts: [i64; 3],
    samples: u32,
}
impl GyroCalibration {
    pub fn push(&mut self, sample: [i16; 3]) {
        if self.samples == u32::MAX {
            return;
        }
        for (sum, value) in self.counts.iter_mut().zip(sample) {
            *sum += i64::from(value);
        }
        self.samples += 1;
    }
    pub fn bias(&self) -> Option<[f32; 3]> {
        (self.samples > 0).then(|| self.counts.map(|s| s as f32 / self.samples as f32))
    }
}

#[derive(Default)]
pub struct FlickStick {
    rim: Option<f32>,
    start_us: u64,
    snap_deg: f32,
    emitted: f32,
}
impl FlickStick {
    /// Incremental yaw in degrees. A snap completes even after an early release.
    pub fn update(&mut self, [x, y]: Stick, now_us: u64, time_ms: u16) -> f32 {
        let mag = x.hypot(y);
        let mut delta = 0.0;
        if mag < 0.65 {
            self.rim = None;
        } else if mag >= 0.9 || self.rim.is_some() {
            let angle = x.atan2(-y);
            if let Some(last) = self.rim {
                delta = angle_delta(angle, last).to_degrees();
            } else {
                // Finish the old turn if a second flick preempts the animation.
                delta = self.snap_deg - self.emitted;
                self.snap_deg = angle.to_degrees();
                self.start_us = now_us;
                self.emitted = 0.0;
            }
            self.rim = Some(angle);
        }
        let elapsed = now_us.saturating_sub(self.start_us);
        let t = if time_ms == 0 {
            1.0
        } else {
            (elapsed as f32 / (f32::from(time_ms) * 1000.0)).min(1.0)
        };
        let total = self.snap_deg * t * t * (3.0 - 2.0 * t);
        delta += total - self.emitted;
        self.emitted = total;
        delta
    }
}

#[derive(Default)]
pub struct GyroState {
    filtered: Stick,
    toggled: bool,
    was_down: bool,
    flick: FlickStick,
}
#[derive(Default, Debug, PartialEq)]
pub struct GyroDelta {
    pub mouse: Stick,
    pub stick: Stick,
}

impl GyroState {
    pub fn update(
        &mut self,
        cfg: &GyroConfig,
        raw: &RawFrame,
        right: Stick,
        mute_tap: bool,
        now_us: u64,
        dt: f32,
    ) -> GyroDelta {
        let mut out = GyroDelta::default();
        if cfg.mode == GyroMode::Off {
            return out;
        }
        if cfg.mode == GyroMode::FlickStick {
            out.mouse[0] =
                self.flick.update(right, now_us, cfg.flick_time_ms) * cfg.pixels_per_degree;
        }
        let pressed = match cfg.activation {
            Activation::Always => true,
            Activation::HoldL2 => raw.l2 > 0 || raw.buttons & buttons::L2 != 0,
            Activation::HoldR2 => raw.r2 > 0 || raw.buttons & buttons::R2 != 0,
            Activation::HoldTouch => {
                raw.buttons & buttons::TOUCH_CLICK != 0 || raw.touch.iter().any(|p| p.active)
            }
            Activation::HoldTouchLeft => raw.touch.iter().any(|p| p.active && p.x < 960),
            Activation::HoldTouchRight => raw.touch.iter().any(|p| p.active && p.x >= 960),
            Activation::ToggleMute => mute_tap,
        };
        let mode = if cfg.activation == Activation::ToggleMute
            && cfg.trigger_mode == GyroTriggerMode::Hold
        {
            GyroTriggerMode::Toggle
        } else {
            cfg.trigger_mode
        };
        let active = match mode {
            GyroTriggerMode::Always => true,
            GyroTriggerMode::Hold => pressed,
            GyroTriggerMode::Suppress => !pressed,
            GyroTriggerMode::Toggle => {
                if pressed && (!self.was_down || cfg.activation == Activation::ToggleMute) {
                    self.toggled = !self.toggled;
                }
                self.toggled
            }
        };
        self.was_down = pressed;
        if !active || raw.is_basic_bt {
            self.filtered = [0.0; 2];
            return out;
        }
        let alpha = if cfg.smoothing_ms > 0.0 {
            1.0 - (-dt * 1000.0 / cfg.smoothing_ms).exp()
        } else {
            1.0
        };
        for (axis, sensor) in [1, 0].into_iter().enumerate() {
            let rate = f32::from(raw.gyro[sensor]) - cfg.bias[sensor];
            let input = rate.signum() * (rate.abs() - cfg.deadzone.max(0.0)).max(0.0);
            self.filtered[axis] += alpha * (input - self.filtered[axis]);
            let change = self.filtered[axis] * cfg.sensitivity;
            if cfg.mode == GyroMode::RightStick {
                // DualSense: 16.4 counts per degree/s; full deflection at 180 degrees/s.
                out.stick[axis] = change / (16.4 * 180.0);
            } else {
                out.mouse[axis] += change * dt;
            }
        }
        out
    }
}
