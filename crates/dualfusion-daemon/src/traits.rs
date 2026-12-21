//! T04 adapters run on the control plane, not in the HID callback.
use dualfusion_ipc::{AudioToHapticsConfig, ForegroundAppInfo, MuteTarget, TestKind};

pub trait AudioBridge: Send {
    fn configure(&mut self, config: &AudioToHapticsConfig, speaker_volume: i8);
    fn mute(&mut self, target: &MuteTarget, muted: bool);
    fn bind(&mut self, _target: &MuteTarget) {}
    /// None means the speaker test. Return false to use the motor fallback.
    fn test(&mut self, kind: Option<TestKind>, duration_ms: u32) -> bool;
}
pub struct NoAudio;
impl AudioBridge for NoAudio {
    fn configure(&mut self, _: &AudioToHapticsConfig, _: i8) {}
    fn mute(&mut self, _: &MuteTarget, _: bool) {}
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
