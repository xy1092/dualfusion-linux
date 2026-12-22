//! 48 kHz stereo bus to left/right voice coils. Construction and coefficient
//! updates belong on configuration changes, not in the per-sample loop.
use dualfusion_ipc::AudioToHapticsConfig;
use std::f64::consts::{PI, SQRT_2};

#[derive(Default, Clone, Copy)]
struct Channel {
    previous: f64,
    hp: f64,
    z1: f64,
    z2: f64,
}

pub struct AudioToHaptics {
    enabled: bool,
    gain: f64,
    threshold: f64,
    separation: f64,
    hp_coeff: f64,
    b0: f64,
    a1: f64,
    a2: f64,
    channels: [Channel; 2],
}

impl AudioToHaptics {
    pub fn new(config: &AudioToHapticsConfig) -> Self {
        let low = f64::from(config.lowpass_hz.clamp(80, 300));
        let high = f64::from(config.highpass_hz.unwrap_or(25)).min(low);
        let k = (PI * low / 48000.0).tan();
        let norm = 1.0 / (1.0 + SQRT_2 * k + k * k);
        Self {
            enabled: config.enabled,
            gain: f64::from(config.gain.max(0.0)),
            threshold: f64::from(config.threshold.clamp(0.0, 1.0)),
            separation: f64::from(config.stereo_separation.unwrap_or(1.0).clamp(0.0, 1.0)),
            hp_coeff: (-2.0 * PI * high / 48000.0).exp(),
            b0: k * k * norm,
            a1: 2.0 * (k * k - 1.0) * norm,
            a2: (1.0 - SQRT_2 * k + k * k) * norm,
            channels: [Channel::default(); 2],
        }
    }

    /// Coefficients are prepared off the audio thread. Gain, threshold and
    /// stereo changes do not interrupt an already-running filter.
    pub fn reconfigure(&mut self, mut next: Self) {
        if self.enabled == next.enabled && self.hp_coeff == next.hp_coeff && self.b0 == next.b0 {
            next.channels = self.channels;
        }
        *self = next;
    }

    pub fn set_gain(&mut self, gain: f32) {
        self.gain = f64::from(gain.max(0.0));
    }

    /// The two slices describe the same time interval.
    pub fn process(&mut self, input: &[[i16; 2]], output: &mut [[i16; 2]]) {
        assert_eq!(input.len(), output.len());
        if !self.enabled {
            output.fill([0; 2]);
            return;
        }
        for (frame, out) in input.iter().zip(output) {
            let mut filtered = [0.0; 2];
            for (i, ch) in self.channels.iter_mut().enumerate() {
                let x = f64::from(frame[i]) / 32768.0;
                ch.hp = self.hp_coeff * (ch.hp + x - ch.previous);
                ch.previous = x;
                let b = self.b0 * ch.hp;
                let y = b + ch.z1;
                ch.z1 = 2.0 * b - self.a1 * y + ch.z2;
                ch.z2 = b - self.a2 * y;
                filtered[i] = y;
            }
            let mid = (filtered[0] + filtered[1]) * 0.5;
            for (sample, y) in out.iter_mut().zip(filtered) {
                let value = mid + (y - mid) * self.separation;
                let knee = if self.threshold == 0.0 {
                    1.0
                } else {
                    ((value.abs() - self.threshold) / (self.threshold * 0.5)).clamp(0.0, 1.0)
                };
                let gated = value * knee * knee * (3.0 - 2.0 * knee);
                *sample = ((gated * self.gain).tanh() * 32767.0).round() as i16;
            }
        }
    }
}
