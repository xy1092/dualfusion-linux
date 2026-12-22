//! T04 adapters run on the control plane, not in the HID callback.
use dualfusion_ipc::{AudioToHapticsConfig, ForegroundAppInfo, MuteTarget, TestKind};

pub trait AudioBridge: Send {
    fn configure(&mut self, config: &AudioToHapticsConfig, speaker_volume: i8);
    /// None binds without writing. Return the observed node value.
    fn mic(&mut self, target: &MuteTarget, desired: Option<bool>) -> Result<bool, String>;
    /// None means the speaker test. Return false to use the motor fallback.
    fn test(&mut self, kind: Option<TestKind>, duration_ms: u32) -> bool;
}
pub struct NoAudio;
impl AudioBridge for NoAudio {
    fn configure(&mut self, _: &AudioToHapticsConfig, _: i8) {}
    fn mic(&mut self, _: &MuteTarget, desired: Option<bool>) -> Result<bool, String> {
        Ok(desired.unwrap_or(false))
    }
    fn test(&mut self, _: Option<TestKind>, _: u32) -> bool {
        false
    }
}

pub trait ForegroundMonitor: Send {
    fn current(&self) -> Option<ForegroundAppInfo>;
    fn changes(&mut self) -> Option<Vec<ForegroundAppInfo>> {
        None
    }
}
#[cfg(test)]
pub struct NoForeground;
#[cfg(test)]
impl ForegroundMonitor for NoForeground {
    fn current(&self) -> Option<ForegroundAppInfo> {
        None
    }
}
