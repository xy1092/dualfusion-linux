//! DualFusion v1: one UTF-8 JSON object per line on the Unix stream socket.
//! Requests are flat (id + op + arguments), replies echo id, and unsolicited
//! events use topic + data. The unversioned examples in ARCHITECTURE.md are v1.
#![forbid(unsafe_code)]

mod framing;
pub use framing::{MAX_LINE_BYTES, decode_line, encode_line};
use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: &str = "v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProtocolVersion {
    #[serde(rename = "v1")]
    V1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputMode {
    Direct,
    Xbox360,
    Ds4,
    Keyboard,
    VirtualDs5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Transport {
    Usb,
    Bluetooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModeTransport {
    Auto,
    Usb,
    Bluetooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Topic {
    State,
    Radial,
    Telemetry,
    BtDebug,
    OpsLog,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MuteTarget {
    Controller,
    DefaultSystemMic,
    NamedTarget(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriggerScope {
    Profile,
    Global,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestKind {
    HapticsLeft,
    HapticsRight,
    HapticsBoth,
    Triggers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RadialAction {
    Open,
    Close,
    Confirm,
    QuickRemap,
    TogglePause,
    ToggleHidePhysical,
    SaveForForeground,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IpcEnvelope {
    pub id: u64,
    /// Absence implies v1. Reject unknown explicit protocol versions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<ProtocolVersion>,
    #[serde(flatten)]
    pub request: IpcRequest,
}

impl IpcEnvelope {
    pub fn new(id: u64, request: IpcRequest) -> Self {
        Self {
            id,
            version: None,
            request,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum IpcRequest {
    GetState,
    Subscribe {
        topics: Vec<Topic>,
        telemetry_hz: u16,
    },
    SetMode {
        mode: OutputMode,
        transport: ModeTransport,
    },
    SetPaused {
        paused: bool,
    },
    SetHidePhysical {
        enabled: bool,
    },
    SetRumble {
        percent: u8,
    },
    SetSpeakerVolume {
        percent: u8,
    },
    SetMicMute {
        muted: bool,
        target: MuteTarget,
    },
    SetAudioToHaptics {
        #[serde(flatten)]
        config: AudioToHapticsConfig,
    },
    SetTriggers {
        scope: TriggerScope,
        sync: bool,
        left: AdaptiveTriggerDto,
        right: AdaptiveTriggerDto,
    },
    TriggerTest {
        kind: TestKind,
        duration_ms: u32,
    },
    ProfileSaveForForeground {
        name: String,
    },
    ProfileUpsert {
        profile: ProfileDto,
    },
    RadialAction {
        action: RadialAction,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum IpcResponse {
    Ok {
        id: u64,
    },
    State {
        id: u64,
        data: DaemonStateSnapshot,
    },
    Error {
        id: u64,
        code: String,
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "topic", content = "data", rename_all = "snake_case")]
pub enum IpcEvent {
    State(DaemonStateSnapshot),
    Radial(RadialStateSnapshot),
    Telemetry(TelemetrySnapshot),
    BtDebug(BtDebugSnapshot),
    OpsLog(OpsLogEntry),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum AdaptiveTriggerDto {
    Off,
    Feedback {
        position: u8,
        strength: u8,
    },
    Weapon {
        position: u8,
        end_position: u8,
        strength: u8,
    },
    Vibration {
        position: u8,
        amplitude: u8,
        frequency_hz: u8,
    },
    MultiFeedback {
        strengths: [u8; 10],
    },
    SlopeFeedback {
        position: u8,
        end_position: u8,
        strength: u8,
        end_strength: u8,
    },
    MultiVibration {
        amplitudes: [u8; 10],
        frequency_hz: u8,
    },
    Raw {
        bytes: [u8; 11],
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AudioToHapticsConfig {
    pub enabled: bool,
    pub gain: f32,
    pub lowpass_hz: u16,
    pub threshold: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highpass_hz: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stereo_separation: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileDto {
    pub id: String,
    pub name: String,
    pub is_global: bool,
    pub steam_app_ids: Vec<u32>,
    pub niri_app_ids: Vec<String>,
    pub process_names: Vec<String>,
    pub foreground_only: bool,
    pub wired_mode: OutputMode,
    pub bt_mode: OutputMode,
    pub rumble_percent: u8,
    /// -1 selects automatic volume.
    pub speaker_volume: i8,
    pub sync: bool,
    pub left: AdaptiveTriggerDto,
    pub right: AdaptiveTriggerDto,
    pub audio_to_haptics: AudioToHapticsConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControllerModel {
    None,
    #[serde(rename = "dualsense")]
    DualSense,
    #[serde(rename = "dualsense_edge")]
    DualSenseEdge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatteryState {
    pub percent: u8,
    pub charging: bool,
    pub full: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PollingStats {
    pub hz: u32,
    pub p50_us: u32,
    pub p95_us: u32,
    pub p99_us: u32,
    pub max_us: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForegroundSource {
    Niri,
    Steam,
    Proc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForegroundAppInfo {
    pub source: ForegroundSource,
    pub app_id: String,
    pub title: String,
    pub pid: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DaemonStateSnapshot {
    pub model: ControllerModel,
    pub transport: Option<Transport>,
    pub battery: Option<BatteryState>,
    pub active_profile_id: Option<String>,
    pub editing_profile_id: Option<String>,
    pub wired_mode: OutputMode,
    pub bt_mode: OutputMode,
    pub effective_mode: OutputMode,
    pub paused: bool,
    pub hide_physical: bool,
    #[serde(default)]
    pub edge_persona: bool,
    #[serde(default)]
    pub isolation_degraded: bool,
    pub polling: PollingStats,
    pub muted: bool,
    pub mute_target: MuteTarget,
    pub foreground: Option<ForegroundAppInfo>,
    pub audio_to_haptics: AudioToHapticsConfig,
    pub health_warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreenAnchor {
    TopLeft,
    TopCenter,
    TopRight,
    Center,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RadialSector {
    None,
    Xbox360,
    Direct,
    VirtualDs5,
    Keyboard,
    Ds4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SliderTarget {
    Rumble,
    SpeakerVol,
    A2hGain,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadialStateSnapshot {
    pub open: bool,
    pub anchor: ScreenAnchor,
    pub highlighted_sector: RadialSector,
    pub right_stick_angle_deg: f32,
    pub right_stick_magnitude: f32,
    pub slider_target: SliderTarget,
    pub slider_value: f32,
    pub battery: Option<BatteryState>,
    pub quick_actions: Vec<RadialAction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TouchPoint {
    pub active: bool,
    pub id: u8,
    pub x: u16,
    pub y: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub lx: u8,
    pub ly: u8,
    pub rx: u8,
    pub ry: u8,
    pub l2: u8,
    pub r2: u8,
    pub buttons: u32,
    pub gyro: [i16; 3],
    pub accel: [i16; 3],
    pub touch: [TouchPoint; 2],
    pub left_trigger: AdaptiveTriggerDto,
    pub right_trigger: AdaptiveTriggerDto,
    pub polling_histogram: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BtDebugSnapshot {
    pub packets_31: u64,
    pub packets_32: u64,
    pub packets_36: u64,
    pub mic_packets: u64,
    pub haptic_peak_pct: u8,
    pub audio_peak_pct: u8,
    pub mic_peak_pct: u8,
    pub opus_version: String,
    pub write_errors: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpsLogEntry {
    pub timestamp_us: u64,
    pub raw_input: String,
    pub mapped_output: String,
}

#[cfg(test)]
mod tests;
