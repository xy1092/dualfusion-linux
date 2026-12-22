//! Pure controller and audio state machines. Timestamps are monotonic microseconds.
//! File IO, profile replacement, IPC serialization and log formatting are control-plane work.
#![forbid(unsafe_code)]

pub mod a2h;
pub mod axes;
pub mod engine;
pub mod gyro;
pub mod mapping;
pub mod profiles;
pub mod radial;
pub mod telemetry;
pub mod touchpad;

pub use dualfusion_ipc::OutputMode;
pub use dualfusion_proto::{RawFrame, Transport};
pub use engine::*;
pub use mapping::KeyboardMouseDelta;
pub use profiles::{
    AccentPreset, AppLanguage, AppSettings, Profile, ProfileStore, SurfaceStyle, UiScale,
};

pub(crate) fn seconds(us: u64) -> f32 {
    us as f32 * 1e-6
}
