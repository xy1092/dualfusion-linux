//! Non-RT state, profile persistence and serialization of the latest observations.
use crate::{
    devices::Diagnostics,
    linux::hidraw::Identity,
    mock::{self, Injection, Stick},
    traits::{AudioBridge, ForegroundMonitor},
    worker::{Bus, SampleTime, Update},
};
use dualfusion_core::{
    AppSettings, Profile, ProfileStore, RawFrame, Transport as Link,
    gyro::GyroCalibration,
    mapping::KeyboardConfig,
    profiles::{AdaptiveTriggerProfile, AppIdentity, validate_audio},
    radial::RadialSession,
    telemetry::{LatencyHistogram, OpsFrame},
    touchpad::TouchpadMode,
};
use dualfusion_ipc::*;
use dualfusion_proto::{AdaptiveTriggerEffect as Effect, ControllerModel as Model};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    env, fs, io,
    path::PathBuf,
    sync::{Arc, atomic::Ordering},
    time::Instant,
};
use tokio::sync::broadcast;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Extra {
    GetControlMeta,
    ProfileExport {
        profile_id: Option<String>,
    },
    ProfileImport {
        json: String,
        target_profile_id: Option<String>,
    },
    GetAppSettings,
    SetAppSettings {
        patch: Value,
    },
    ResetAppSettings,
    ProfileList,
    // The top-level numeric "id" always belongs to the v1 envelope.
    ProfileGet {
        profile_id: Option<String>,
    },
    ProfilePatch {
        profile_id: Option<String>,
        patch: Value,
    },
    ProfileSelect {
        profile_id: String,
    },
    ProfileDelete {
        profile_id: String,
    },
    ProfileApplyDesktopPreset {
        profile_id: Option<String>,
    },
    ProfileClearKeyboardPreset {
        profile_id: Option<String>,
    },
    ProfileReset {
        profile_id: Option<String>,
    },
    CalibrateGyro {
        reset: Option<bool>,
        profile_id: Option<String>,
    },
    GetSystemHealth,
    GetOpsLog {
        limit: Option<usize>,
    },
    ClearOpsLog,
    GetDiagnosticsReport,
    GetBtDebug,
    PollInfo,
    SetUsbPolling {
        enabled: bool,
    },
    ClearGlobalTriggers,
    MuteTarget {
        target: MuteTarget,
    },
    AudioRoute {
        headset: bool,
    },
    SpeakerTest {
        duration_ms: u32,
    },
    MockButton {
        button: String,
        down: bool,
    },
    MockStick {
        stick: Stick,
        x: u8,
        y: u8,
    },
    MockTransport {
        transport: Transport,
    },
    MockRadial {
        open: bool,
    },
    MockBt {
        report: u8,
    },
}

fn effect(dto: AdaptiveTriggerDto) -> Effect {
    use AdaptiveTriggerDto::*;
    match dto {
        Off => Effect::Off,
        Feedback { position, strength } => Effect::Feedback {
            start_pos: position,
            force: strength,
        },
        Weapon {
            position,
            end_position,
            strength,
        } => Effect::Weapon {
            start_pos: position,
            end_pos: end_position,
            force: strength,
        },
        Vibration {
            position,
            amplitude,
            frequency_hz,
        } => Effect::Vibration {
            start_pos: position,
            amplitude,
            frequency_hz,
        },
        MultiFeedback { strengths } => Effect::MultiFeedback { strengths },
        SlopeFeedback {
            position,
            end_position,
            strength,
            end_strength,
        } => Effect::SlopeFeedback {
            start_pos: position,
            end_pos: end_position,
            start_force: strength,
            end_force: end_strength,
        },
        MultiVibration {
            amplitudes,
            frequency_hz,
        } => Effect::MultiVibration {
            amplitudes,
            frequency_hz,
        },
        Raw { bytes } => Effect::Raw(bytes),
    }
}
fn dto(effect: Effect) -> AdaptiveTriggerDto {
    use AdaptiveTriggerDto::*;
    match effect {
        Effect::Off => Off,
        Effect::Feedback { start_pos, force } => Feedback {
            position: start_pos,
            strength: force,
        },
        Effect::Weapon {
            start_pos,
            end_pos,
            force,
        } => Weapon {
            position: start_pos,
            end_position: end_pos,
            strength: force,
        },
        Effect::Vibration {
            start_pos,
            amplitude,
            frequency_hz,
        } => Vibration {
            position: start_pos,
            amplitude,
            frequency_hz,
        },
        Effect::MultiFeedback { strengths } => MultiFeedback { strengths },
        Effect::SlopeFeedback {
            start_pos,
            end_pos,
            start_force,
            end_force,
        } => SlopeFeedback {
            position: start_pos,
            end_position: end_pos,
            strength: start_force,
            end_strength: end_force,
        },
        Effect::MultiVibration {
            amplitudes,
            frequency_hz,
        } => MultiVibration {
            amplitudes,
            frequency_hz,
        },
        Effect::Bow { .. } => {
            // The v1 DTO can carry Bow losslessly as a raw block.
            let mut bytes = [0; 11];
            effect.encode(&mut bytes);
            Raw { bytes }
        }
        Effect::Raw(bytes) => Raw { bytes },
    }
}

const LOG_CAPACITY: usize = 200;

// Structs merge recursively. Serde's externally tagged enum objects represent
// one complete variant, not a map of independent fields.
fn merge_patch(target: &mut Value, patch: Value, parent: &str) -> Result<()> {
    let Value::Object(fields) = patch else {
        return Err("patch must be an object".into());
    };
    for (key, value) in fields {
        let optional_audio = parent == "audio_to_haptics"
            && matches!(key.as_str(), "highpass_hz" | "stereo_separation");
        if target.get(&key).is_none() && !optional_audio {
            return Err(format!("unknown field: {key}"));
        }
        let tagged = matches!(key.as_str(), "curve" | "lightbar_mode")
            || (parent == "adaptive_triggers" && matches!(key.as_str(), "left" | "right"));
        let slot = &mut target[&key];
        if !tagged && slot.is_object() && value.is_object() {
            merge_patch(slot, value, &key)?;
        } else {
            *slot = value;
        }
    }
    Ok(())
}

fn patched<T: serde::Serialize + serde::de::DeserializeOwned>(
    current: &T,
    patch: Value,
) -> Result<T> {
    let mut value = serde_json::to_value(current).map_err(|e| e.to_string())?;
    merge_patch(&mut value, patch, "")?;
    serde_json::from_value(value).map_err(|e| e.to_string())
}

fn identity(a: &ForegroundAppInfo) -> AppIdentity<'_> {
    AppIdentity {
        steam_app_id: (a.source == ForegroundSource::Steam)
            .then(|| a.app_id.trim_start_matches("steam:").parse().ok())
            .flatten(),
        niri_app_id: (a.source == ForegroundSource::Niri).then_some(&a.app_id),
        process_name: (a.source == ForegroundSource::Proc).then_some(&a.app_id),
    }
}

#[derive(Clone)]
struct FocusedApp {
    window: ForegroundAppInfo,
    steam_id: Option<u32>,
}

impl FocusedApp {
    fn identity(&self) -> AppIdentity<'_> {
        AppIdentity {
            steam_app_id: self.steam_id,
            ..identity(&self.window)
        }
    }

    // The v1 foreground field can display only one source. Keep Steam
    // display priority without discarding the focused Niri ID for matching.
    fn display(mut self) -> ForegroundAppInfo {
        if let Some(id) = self.steam_id {
            self.window.source = ForegroundSource::Steam;
            self.window.app_id = format!("steam:{id}");
        }
        self.window
    }
}

fn sector_mode(sector: RadialSector) -> Option<OutputMode> {
    Some(match sector {
        RadialSector::Xbox360 => OutputMode::Xbox360,
        RadialSector::Direct => OutputMode::Direct,
        RadialSector::Ds4 => OutputMode::Ds4,
        RadialSector::Keyboard => OutputMode::Keyboard,
        RadialSector::VirtualDs5 => OutputMode::VirtualDs5,
        RadialSector::None => return None,
    })
}

pub struct Control {
    editing: String,
    epoch: u64,
    state_revision: u64,
    quick_remap_seq: u64,
    radial_close_seq: u64,
    residents: Vec<ForegroundAppInfo>,
    running_order: Vec<String>,
    radial_app: Option<FocusedApp>,
    slider_dirty: bool,
    stationary: VecDeque<[i16; 3]>,
    pub bus: Arc<Bus>,
    pub logs: broadcast::Sender<OpsFrame>,
    history: VecDeque<OpsLogEntry>,
    start: Instant,
    settings: AppSettings,
    override_radial: bool,
    mock: bool,
    mock_jspoll: bool,
    poll_job: Option<std::thread::JoinHandle<io::Result<()>>>,
    poll_error: Option<String>,
    profile: Profile,
    store: ProfileStore,
    directory: Option<PathBuf>,
    global: Option<AdaptiveTriggerProfile>,
    id: Option<Identity>,
    raw: RawFrame,
    paused: bool,
    hide: bool,
    muted: bool,
    target: MuteTarget,
    radial: RadialStateSnapshot,
    polling: LatencyHistogram,
    diag: Diagnostics,
    audio: Box<dyn AudioBridge>,
    foreground: Box<dyn ForegroundMonitor>,
    warning: Option<String>,
}
type Result<T> = std::result::Result<T, String>;
impl Control {
    pub fn new(
        bus: Arc<Bus>,
        mock: bool,
        store: ProfileStore,
        directory: Option<PathBuf>,
        mut audio: Box<dyn AudioBridge>,
        foreground: Box<dyn ForegroundMonitor>,
    ) -> io::Result<Self> {
        let settings = match directory.as_ref().map(AppSettings::load).transpose() {
            Ok(settings) => settings,
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        let profile = store.resolve(None, &[]).cloned().unwrap_or_default();
        audio.configure(&profile.audio_to_haptics, profile.speaker_volume);
        let mut control = Self {
            bus,
            logs: broadcast::channel(256).0,
            history: VecDeque::with_capacity(LOG_CAPACITY),
            start: Instant::now(),
            editing: profile.id.clone(),
            epoch: 0,
            state_revision: 0,
            quick_remap_seq: 0,
            radial_close_seq: 0,
            residents: Vec::new(),
            running_order: Vec::new(),
            radial_app: None,
            slider_dirty: false,
            stationary: VecDeque::with_capacity(64),
            override_radial: settings
                .as_ref()
                .is_some_and(|s| s.override_radial.unwrap_or(true)),
            settings: settings.unwrap_or_default(),
            mock,
            mock_jspoll: false,
            poll_job: None,
            poll_error: None,
            profile,
            store,
            directory,
            global: None,
            id: None,
            raw: RawFrame::default(),
            paused: false,
            hide: false,
            muted: false,
            target: MuteTarget::Controller,
            radial: RadialSession::default().snapshot().clone(),
            polling: LatencyHistogram::default(),
            diag: Diagnostics::default(),
            audio,
            foreground,
            warning: None,
        };
        control.configure_audio();
        control.sync_radial();
        Ok(control)
    }

    fn record(&mut self, entry: OpsLogEntry) {
        if self.history.len() == LOG_CAPACITY {
            self.history.pop_front();
        }
        self.history.push_back(entry);
    }

    fn action(&mut self, message: impl Into<String>) {
        self.record(OpsLogEntry {
            timestamp_us: self.start.elapsed().as_micros() as u64,
            raw_input: "control".into(),
            mapped_output: message.into(),
        });
    }

    fn recent(&self, limit: usize) -> impl Iterator<Item = &OpsLogEntry> {
        self.history
            .iter()
            .skip(self.history.len().saturating_sub(limit))
    }

    fn focused_app(&self) -> Option<FocusedApp> {
        let window = self.foreground.current()?;
        let steam_id = if window.source == ForegroundSource::Niri && window.pid.is_some() {
            self.residents
                .iter()
                .find(|app| app.source == ForegroundSource::Steam && app.pid == window.pid)
                .and_then(|app| identity(app).steam_app_id)
        } else {
            identity(&window).steam_app_id
        };
        Some(FocusedApp { window, steam_id })
    }

    fn follow_focus(&mut self) -> Result<()> {
        let foreground = self.focused_app();
        let focus = foreground.as_ref().map(FocusedApp::identity);
        let profiles = &self.store.profiles;
        let focused = profiles
            .iter()
            .find(|p| !p.is_global && focus.as_ref().is_some_and(|app| p.matches(app)));
        let mut running = Vec::new();
        for p in profiles
            .iter()
            .filter(|p| !p.is_global && !p.foreground_only)
        {
            if self.residents.iter().any(|a| p.matches(&identity(a))) || focused == Some(p) {
                running.push(p.id.clone());
            }
        }
        self.running_order.retain(|id| running.contains(id));
        for id in running {
            if !self.running_order.contains(&id) {
                self.running_order.push(id);
            }
        }
        if let Some(p) = focused.filter(|p| !p.foreground_only) {
            self.running_order.retain(|id| *id != p.id);
            self.running_order.insert(0, p.id.clone());
        }
        if !self.settings.auto_switch {
            return Ok(());
        }
        let selected = focused
            .or_else(|| {
                self.running_order
                    .first()
                    .and_then(|id| profiles.iter().find(|p| p.id == *id))
            })
            .or_else(|| profiles.iter().find(|p| p.is_global));
        if let Some(p) = selected
            && p.id != self.profile.id
        {
            self.select(p.clone())?;
        }
        Ok(())
    }

    fn set_radial_open(&mut self, open: bool) {
        if self.radial.open == open {
            return;
        }
        if open {
            self.radial_app = self.focused_app();
        } else {
            self.radial_close_seq += 1;
        }
        self.state_revision += 1;
        self.radial.open = open;
    }

    // Expose edges even if a close and reopen fall between state snapshots.
    // The extra JSON fields are ignored by typed v1 clients.
    pub fn add_control_meta(&self, data: &mut Value) {
        data["quick_remap_seq"] = self.quick_remap_seq.into();
        data["radial_open"] = self.radial.open.into();
        data["radial_close_seq"] = self.radial_close_seq.into();
        data["state_revision"] = self.state_revision.into();
    }

    fn quick_remap(&mut self) {
        self.quick_remap_seq += 1;
        self.state_revision += 1;
        self.action("quick_remap");
    }

    fn gyro_sample(&mut self, raw: RawFrame) {
        // 16.4 counts per degree/s. Reject moving windows rather than
        // persisting a recent turn as a large stationary offset.
        if raw.is_basic_bt || raw.gyro.iter().any(|v| v.unsigned_abs() > 82) {
            self.stationary.clear();
        } else {
            if self.stationary.len() == 64 {
                self.stationary.pop_front();
            }
            self.stationary.push_back(raw.gyro);
        }
    }

    pub fn drain(&mut self) {
        if self.poll_job.as_ref().is_some_and(|job| job.is_finished()) {
            self.poll_error = self
                .poll_job
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("polling worker stopped")))
                .err()
                .map(|e| e.to_string());
            self.polling = LatencyHistogram::default();
        }
        if !self.mock {
            self.muted = self
                .bus
                .audio
                .muted
                .load(std::sync::atomic::Ordering::Acquire);
        }
        while let Some(s) = self.bus.frames.pop() {
            if s.id != self.id || matches!(s.time, SampleTime::Stale) {
                self.polling = LatencyHistogram::default();
                self.stationary.clear();
                self.id = s.id;
            }
            if let SampleTime::Frame(time) = s.time {
                self.polling.record(time);
                self.gyro_sample(s.raw);
            }
            self.raw = s.raw;
            self.diag = s.diag;
            if let Some(log) = s.log {
                self.record(log.to_ipc());
                let _ = self.logs.send(log);
            }
            if s.epoch != self.epoch {
                continue;
            }
            if let Some(w) = s.wheel {
                self.set_radial_open(w.open);
                self.radial.highlighted_sector = w.sector;
                self.radial.right_stick_angle_deg = w.angle;
                self.radial.right_stick_magnitude = w.magnitude;
                if w.open {
                    self.radial.slider_target = w.target;
                }
                self.radial.slider_value = w.value;
                self.radial.battery = self.battery();
            } else {
                self.set_radial_open(false);
                self.radial.battery = None;
            }
        }
        while let Some(s) = self.bus.actions.pop() {
            if s.tap && self.mock {
                self.muted = !self.muted;
            }
            let a = s.changes;
            self.paused ^= a.toggle_pause;
            self.hide ^= a.toggle_hide;
            if a.toggle_pause {
                self.action(if self.paused { "pause" } else { "resume" });
            }
            if a.toggle_hide {
                self.action(format!("hide_physical: {}", self.hide));
            }
            if a.quick_remap {
                self.quick_remap();
            }
            if s.epoch != self.epoch {
                continue;
            }
            if let Some(mode) = a.confirm {
                self.profile.set_mode(s.transport, mode);
                self.slider_dirty = true;
                self.action(format!("mode: {mode:?}"));
            }
            if let Some((target, value)) = a.slider {
                match target {
                    SliderTarget::Rumble => self.profile.rumble_percent = value.round() as u8,
                    SliderTarget::SpeakerVol => self.profile.speaker_volume = value.round() as i8,
                    SliderTarget::A2hGain => self.profile.audio_to_haptics.gain = value,
                }
                self.slider_dirty = true;
                if target != SliderTarget::Rumble {
                    self.audio
                        .configure(&self.profile.audio_to_haptics, self.profile.speaker_volume);
                }
            }
            if a.save_foreground
                && let Err(e) = self.save_radial(s.sector, s.transport)
            {
                self.warning = Some(e);
            }
        }
        // Commit a slider drag once on close, not at the HID report rate.
        if self.slider_dirty
            && !self.radial.open
            && let Err(e) = self.flush_slider()
        {
            self.warning = Some(e);
        }
        if let Some(apps) = self.foreground.changes() {
            self.residents = apps;
            if let Err(e) = self.follow_focus() {
                self.warning = Some(e);
            }
        }
    }

    fn flush_slider(&mut self) -> Result<()> {
        if !self.slider_dirty {
            return Ok(());
        }
        self.slider_dirty = false;
        let mut next = self.store.clone();
        if let Some(stored) = next.profiles.iter_mut().find(|p| p.id == self.profile.id) {
            *stored = self.profile.clone();
        }
        self.commit(next, None)
    }

    fn link(&self) -> Link {
        self.id.map_or(Link::Usb, |id| id.transport)
    }
    fn battery(&self) -> Option<BatteryState> {
        let b = self.raw.battery;
        (self.id.is_some() && !self.raw.is_basic_bt && b.percent != 0).then_some(BatteryState {
            percent: b.percent,
            charging: b.charging,
            full: b.full,
        })
    }

    fn state(&self) -> DaemonStateSnapshot {
        let mut warnings = Vec::new();
        if let Some(warning) = &self.warning {
            warnings.push(warning.clone());
        }
        if !self.mock
            && !self
                .bus
                .audio
                .online
                .load(std::sync::atomic::Ordering::Acquire)
        {
            warnings.push("PipeWire unavailable; HID controls remain active".into());
        }
        if self.diag.open_failed {
            warnings.push("Cannot open controller: check hidraw access".into());
        }
        if self.diag.isolation_degraded {
            warnings.push("Physical input isolation incomplete".into());
        }
        if self.diag.auxiliary_failed {
            warnings.push("Auxiliary keyboard/mouse unavailable: check uinput access".into());
        }
        if self.diag.virtual_failed {
            warnings.push("Virtual output unavailable: check uinput/uhid access".into());
        }
        let polling = self.polling.snapshot().stats;
        if !self.mock && self.id.is_some_and(|id| id.transport == Link::Usb) {
            if polling.hz > 0 && polling.hz < 950 {
                warnings.push(crate::overclock::guidance(true, &polling).into());
            }
            if self.profile.audio_to_haptics.enabled
                && !self
                    .bus
                    .audio
                    .usb_available
                    .load(std::sync::atomic::Ordering::Acquire)
            {
                warnings.push("No four-channel DualSense USB output. Select the surround-40 profile or set DUALFUSION_USB_SINK to its PipeWire node.name.".into());
            }
        }
        let p = &self.profile;
        DaemonStateSnapshot {
            model: match self.id.map(|id| id.model) {
                None => ControllerModel::None,
                Some(Model::DualSense) => ControllerModel::DualSense,
                Some(Model::DualSenseEdge) => ControllerModel::DualSenseEdge,
            },
            transport: self.id.map(|id| match id.transport {
                Link::Usb => Transport::Usb,
                Link::Bluetooth => Transport::Bluetooth,
            }),
            battery: self.battery(),
            active_profile_id: Some(p.id.clone()),
            editing_profile_id: Some(self.editing.clone()),
            wired_mode: p.wired_mode,
            bt_mode: p.bt_mode,
            effective_mode: if self.mock {
                p.mode(self.link())
            } else {
                self.diag
                    .effective_mode
                    .unwrap_or_else(|| p.mode(self.link()))
            },
            paused: self.paused,
            hide_physical: self.hide,
            edge_persona: self.profile.edge_persona,
            isolation_degraded: self.diag.isolation_degraded,
            polling,
            muted: self.muted,
            mute_target: self.target.clone(),
            foreground: self.focused_app().map(FocusedApp::display),
            audio_to_haptics: p.audio_to_haptics,
            health_warnings: warnings,
        }
    }
    pub fn event(&self, topic: Topic) -> Option<IpcEvent> {
        let f = self.raw;
        Some(match topic {
            Topic::State => IpcEvent::State(self.state()),
            Topic::Radial => IpcEvent::Radial(self.radial.clone()),
            Topic::Telemetry => {
                let [left, right] = self.profile.adaptive_triggers.effects(self.global.as_ref());
                IpcEvent::Telemetry(TelemetrySnapshot {
                    lx: f.lx,
                    ly: f.ly,
                    rx: f.rx,
                    ry: f.ry,
                    l2: f.l2,
                    r2: f.r2,
                    buttons: f.buttons,
                    gyro: f.gyro,
                    accel: f.accel,
                    touch: f.touch.map(|p| TouchPoint {
                        active: p.active,
                        id: p.id,
                        x: p.x,
                        y: p.y,
                    }),
                    left_trigger: dto(left),
                    right_trigger: dto(right),
                    polling_histogram: self.polling.snapshot().buckets.to_vec(),
                })
            }
            Topic::BtDebug => {
                if !self.mock {
                    let mut stats = self.bus.audio.stats.snapshot();
                    stats.write_errors += self.diag.write_errors;
                    return Some(IpcEvent::BtDebug(stats));
                }
                let [packets_31, packets_32, packets_36, mic_packets] = self.diag.packets;
                IpcEvent::BtDebug(BtDebugSnapshot {
                    packets_31,
                    packets_32,
                    packets_36,
                    mic_packets,
                    haptic_peak_pct: self.diag.haptic_peak,
                    audio_peak_pct: self.diag.audio_peak,
                    mic_peak_pct: 0,
                    opus_version: if self.mock { "mock" } else { "unavailable" }.into(),
                    write_errors: self.diag.write_errors,
                })
            }
            Topic::OpsLog => return None,
        })
    }

    fn send(&self, update: Update) -> Result<()> {
        self.bus
            .commands
            .push(update)
            .map_err(|_| "controller queue full".into())
    }
    fn configure_audio(&self) {
        let audio = &self.bus.audio;
        audio
            .headset
            .store(self.settings.bt_audio_headset, Ordering::Release);
        audio
            .allow_bt_mic
            .store(self.settings.allow_bt_mic, Ordering::Release);
        audio.pw_wake.signal();
        audio.bt_wake.signal();
    }

    // Keep the editable profile lossless. Only the worker copy gets software
    // overrides; installations without settings.json retain legacy bindings.
    fn effective(&self, profile: &Profile) -> Profile {
        let mut p = profile.clone();
        if self.override_radial {
            p.radial_trigger = self.settings.radial_trigger;
            p.anchor = self.settings.radial_anchor;
            p.slider_target = self.settings.slider_target;
        }
        p
    }

    pub fn worker_profile(&self) -> Profile {
        self.effective(&self.profile)
    }

    fn sync_radial(&mut self) {
        self.radial.anchor = if self.override_radial {
            self.settings.radial_anchor
        } else {
            self.profile.anchor
        };
        self.radial.slider_target = if self.override_radial {
            self.settings.slider_target
        } else {
            self.profile.slider_target
        };
    }

    // Control is the only command producer. Reserve space before committing
    // files: the worker can only free slots while we save.
    fn check_capacity(&self) -> Result<()> {
        if self.bus.commands.is_full() {
            return Err("controller queue full".into());
        }
        Ok(())
    }

    fn save_settings(&mut self, settings: AppSettings) -> Result<Value> {
        let override_radial = settings.override_radial.unwrap_or(true);
        let update = override_radial
            && (!self.override_radial
                || settings.radial_trigger != self.settings.radial_trigger
                || settings.radial_anchor != self.settings.radial_anchor
                || settings.slider_target != self.settings.slider_target);
        let reselect = settings.auto_switch && !self.settings.auto_switch;
        if update {
            self.check_capacity()?;
        }
        if let Some(dir) = &self.directory {
            settings.save(dir).map_err(|e| e.to_string())?;
        }
        self.settings = settings;
        self.override_radial = override_radial;
        self.state_revision += 1;
        self.configure_audio();
        if update {
            self.send(Update::Radial(
                self.settings.radial_trigger,
                self.settings.radial_anchor,
                self.settings.slider_target,
            ))?;
            self.sync_radial();
        }
        if reselect {
            self.follow_focus()?;
        }
        self.action("app settings updated");
        Ok(json!(self.settings))
    }

    fn apply(&mut self, profile: Profile) -> Result<()> {
        let mut live = self.profile.clone();
        live.set_live_params(profile.live_params());
        if live == profile {
            self.send(Update::LiveParams(profile.live_params()))?;
        } else {
            self.send(Update::Profile(Box::new(self.effective(&profile))))?;
            self.epoch += 1;
            self.set_radial_open(false);
            self.radial.highlighted_sector = RadialSector::None;
            self.radial_app = None;
        }
        if self.profile.audio_to_haptics != profile.audio_to_haptics
            || self.profile.speaker_volume != profile.speaker_volume
        {
            self.audio
                .configure(&profile.audio_to_haptics, profile.speaker_volume);
        }
        self.profile = profile;
        self.sync_radial();
        Ok(())
    }

    fn lookup(&self, id: Option<&str>) -> Result<&Profile> {
        match id.unwrap_or(&self.editing) {
            id if id != self.profile.id => self
                .store
                .profiles
                .iter()
                .find(|p| p.id == id)
                .ok_or_else(|| "unknown profile".into()),
            _ => Ok(&self.profile),
        }
    }

    fn select(&mut self, profile: Profile) -> Result<()> {
        self.flush_slider()?;
        self.apply(profile)?;
        self.state_revision += 1;
        self.action(format!(
            "profile selected: {:?}",
            self.profile.mode(self.link())
        ));
        Ok(())
    }

    fn commit(&mut self, next: ProfileStore, active: Option<Profile>) -> Result<()> {
        if active.is_some() {
            self.check_capacity()?;
        }
        if let Some(dir) = &self.directory {
            next.save(dir).map_err(|e| e.to_string())?;
        } else {
            next.validate().map_err(|e| e.to_string())?;
        }
        if let Some(profile) = active {
            self.apply(profile)?;
            self.slider_dirty = false;
        }
        self.store = next;
        self.state_revision += 1;
        Ok(())
    }

    fn persist(&mut self, profile: Profile) -> Result<()> {
        let mut next = self.store.clone();
        let reselect = next
            .profiles
            .iter()
            .find(|p| p.id == profile.id)
            .is_none_or(|old| {
                old.foreground_only != profile.foreground_only
                    || old.steam_app_ids != profile.steam_app_ids
                    || old.niri_app_ids != profile.niri_app_ids
                    || old.process_names != profile.process_names
            });
        if let Some(existing) = next.profiles.iter_mut().find(|p| p.id == profile.id) {
            if existing.is_global != profile.is_global {
                return Err("cannot change global role".into());
            }
            *existing = profile.clone();
        } else {
            if profile.is_global || next.profiles.len() >= 256 {
                return Err("invalid global or too many profiles".into());
            }
            next.profiles.push(profile.clone());
        }
        self.commit(next, (profile.id == self.profile.id).then_some(profile))?;
        if reselect {
            self.follow_focus()?;
        }
        self.action("profile saved");
        Ok(())
    }

    fn delete(&mut self, id: &str) -> Result<()> {
        if self.lookup(Some(id))?.is_global {
            return Err("cannot delete global profile".into());
        }
        let mut next = self.store.clone();
        next.profiles.retain(|p| p.id != id);
        let fallback = if self.profile.id == id {
            Some(
                next.resolve(None, &[])
                    .ok_or("missing global profile")?
                    .clone(),
            )
        } else {
            None
        };
        self.commit(next, fallback)?;
        if self.editing == id {
            self.editing = self.profile.id.clone();
        }
        self.follow_focus()?;
        self.action("profile deleted");
        Ok(())
    }

    fn edit_profile(
        &mut self,
        id: Option<String>,
        edit: impl FnOnce(&mut Profile) -> Result<()>,
    ) -> Result<Value> {
        let mut p = self.lookup(id.as_deref())?.clone();
        edit(&mut p)?;
        let result = json!(p);
        self.persist(p)?;
        Ok(result)
    }

    fn save_foreground(&mut self, name: String) -> Result<()> {
        if name.trim().is_empty() || name.len() > 256 {
            return Err("invalid profile name".into());
        }
        let app = self.focused_app().ok_or("no foreground application")?;
        self.save_for_app(app, name, self.profile.clone())
    }

    fn save_radial(&mut self, sector: RadialSector, transport: Link) -> Result<()> {
        let app = self
            .radial_app
            .clone()
            .ok_or("no foreground application when radial opened")?;
        let mut p = self.profile.clone();
        if let Some(mode) = sector_mode(sector) {
            p.set_mode(transport, mode);
        }
        self.save_for_app(app, "Foreground".into(), p)
    }

    fn save_for_app(&mut self, app: FocusedApp, name: String, mut p: Profile) -> Result<()> {
        if let Some(existing) = self
            .store
            .profiles
            .iter()
            .find(|p| !p.is_global && p.matches(&app.identity()))
        {
            return self.persist(existing.with_parameters_from(&p));
        }
        let ids = app.identity();
        p.name = name;
        p.id = match ids.steam_app_id {
            Some(id) => format!("fg:steam:{id}"),
            None => format!("fg:{}", app.window.app_id),
        };
        if self.store.profiles.iter().any(|other| other.id == p.id) {
            return Err("foreground profile id already in use".into());
        }
        p.is_global = false;
        p.foreground_only = true;
        p.steam_app_ids = ids.steam_app_id.into_iter().collect();
        p.niri_app_ids = ids.niri_app_id.into_iter().map(str::to_owned).collect();
        p.process_names = ids.process_name.into_iter().map(str::to_owned).collect();
        self.persist(p)
    }

    fn set_mic(&mut self, target: MuteTarget, desired: Option<bool>) -> Result<()> {
        if let MuteTarget::NamedTarget(name) = &target
            && (name.is_empty()
                || name.starts_with('@')
                || name.len() >= 512
                || name.contains('\0'))
        {
            return Err("invalid PipeWire node name".into());
        }
        self.check_capacity()?;
        let muted = self.audio.mic(&target, desired)?;
        if desired.is_some_and(|requested| requested != muted) {
            return Err("microphone mute readback mismatch".into());
        }
        self.send(Update::Mute(muted))?;
        self.target = target;
        self.muted = muted;
        Ok(())
    }

    fn test(&mut self, kind: Option<TestKind>, duration: u32) -> Result<()> {
        if !(1..=10_000).contains(&duration) {
            return Err("test duration must be 1..10000 ms".into());
        }
        if kind.is_none()
            && !self.mock
            && self.bus.audio.transport.load(Ordering::Acquire) == crate::audio::BT
            && !self.bus.audio.opus_available.load(Ordering::Acquire)
        {
            return Err("Bluetooth speaker test requires Opus".into());
        }
        if self.audio.test(kind, duration) {
            return Ok(());
        }
        if kind.is_none() && !self.mock {
            return Err("speaker needs the audio bridge".into());
        }
        self.send(Update::Test(kind, duration))
    }

    fn poll_info(&self) -> Value {
        let mut info = crate::overclock::report(
            self.diag.usb,
            self.id.is_some_and(|id| id.transport == Link::Usb),
            self.mock.then_some(self.mock_jspoll),
            &self.polling.snapshot().stats,
        );
        info["pending"] = self.poll_job.is_some().into();
        info["toggle_error"] = json!(self.poll_error);
        info
    }
    fn system_health(&self) -> Value {
        use rustix::fs::{Access, access};
        let hidraw_count = fs::read_dir("/dev")
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.file_name().as_encoded_bytes().starts_with(b"hidraw"))
            .count();
        let jspoll = fs::read_to_string("/sys/module/usbhid/parameters/jspoll")
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .or_else(|| {
                fs::read_to_string("/proc/cmdline")
                    .ok()?
                    .split_ascii_whitespace()
                    .rev()
                    .find_map(|s| s.strip_prefix("usbhid.jspoll=")?.parse().ok())
            });
        let audio = &self.bus.audio;
        json!({
            "uhid_accessible": access("/dev/uhid", Access::READ_OK | Access::WRITE_OK).is_ok(),
            "uinput_accessible": access("/dev/uinput", Access::READ_OK | Access::WRITE_OK).is_ok(),
            "hidraw_count": hidraw_count,
            "acl_helper_present": crate::linux::hidhide::helper_available(),
            "pipewire_online": self.mock || audio.online.load(Ordering::Acquire),
            "usb_sink_ready": audio.usb_available.load(Ordering::Acquire),
            "jspoll_ready": jspoll == Some(1),
            "config_dir": self.directory.as_deref().map(|p| p.to_string_lossy()).unwrap_or_default(),
            "version": env!("CARGO_PKG_VERSION"),
        })
    }

    fn diagnostics(&self) -> String {
        use std::fmt::Write;
        let kernel = fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
        let release = fs::read_to_string("/etc/os-release").unwrap_or_default();
        let os = release
            .lines()
            .find_map(|line| line.strip_prefix("PRETTY_NAME="))
            .unwrap_or("Linux");
        let mut health = self.system_health();
        health["config_dir"] = json!("[redacted]");
        let Some(IpcEvent::BtDebug(bt)) = self.event(Topic::BtDebug) else {
            unreachable!()
        };
        // Do not include user-defined names, bindings, foreground metadata,
        // raw sensor values, key masks or filesystem paths in exported reports.
        let state = self.state();
        let profile = json!({
            "is_global": self.profile.is_global,
            "wired_mode": state.wired_mode, "bt_mode": state.bt_mode,
            "effective_mode": state.effective_mode, "paused": state.paused,
            "controller": state.model, "transport": state.transport,
        });
        let mut report = format!(
            "DualFusion version: {}\nOS: {}\nkernel: {}\nsystem_health: {health}\npoll_info: {}\nbt_debug: {}\napp_settings: {}\nactive_profile: {profile}\nhealth_warnings: {}\nops_log (last 20):\n",
            env!("CARGO_PKG_VERSION"),
            os.trim_matches('"'),
            kernel.trim(),
            self.poll_info(),
            json!(bt),
            json!(self.settings),
            json!(state.health_warnings)
        );
        for entry in self.recent(20) {
            let message = if entry.raw_input == "control" {
                &entry.mapped_output
            } else {
                "controller frame [redacted]"
            };
            let _ = writeln!(report, "{} us: {message}", entry.timestamp_us);
        }
        report
    }

    fn extra(&mut self, id: u64, extra: Extra) -> Result<Value> {
        let ok = |data: Value| json!({"id":id, "status":"ok", "data":data});
        let inject = match extra {
            Extra::GetControlMeta => {
                let mut meta = json!({});
                self.add_control_meta(&mut meta);
                return Ok(ok(meta));
            }
            Extra::ProfileExport { profile_id } => {
                let profile = self.lookup(profile_id.as_deref())?;
                let json = serde_json::to_string_pretty(profile).map_err(|e| e.to_string())?;
                let response = ok(json!({"json":json}));
                encode_line(&response).map_err(|e| e.to_string())?;
                return Ok(response);
            }
            Extra::ProfileImport {
                json,
                target_profile_id,
            } => {
                let document: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
                if ![
                    "id",
                    "name",
                    "is_global",
                    "button_map",
                    "keyboard_preset",
                    "audio_to_haptics",
                ]
                .iter()
                .all(|k| document.get(k).is_some())
                {
                    return Err("expected an exported profile".into());
                }
                let mut p: Profile = serde_json::from_value(document).map_err(|e| e.to_string())?;
                if let Some(id) = target_profile_id {
                    p = self.lookup(Some(&id))?.with_parameters_from(&p);
                }
                self.persist(p.clone())?;
                return Ok(ok(json!(p)));
            }
            Extra::GetAppSettings => return Ok(ok(json!(self.settings))),
            Extra::SetAppSettings { patch } => {
                let radial = ["radial_trigger", "radial_anchor", "slider_target"]
                    .iter()
                    .any(|key| patch.get(key).is_some());
                let mut settings: AppSettings = patched(&self.settings, patch)?;
                settings.override_radial = Some(self.override_radial || radial);
                return self.save_settings(settings).map(ok);
            }
            Extra::ResetAppSettings => return self.save_settings(AppSettings::default()).map(ok),
            Extra::ProfileGet { profile_id } => {
                return Ok(ok(json!(self.lookup(profile_id.as_deref())?)));
            }
            Extra::ProfileSelect { profile_id } => {
                self.select(self.lookup(Some(&profile_id))?.clone())?;
                self.editing = profile_id;
                return Ok(ok(json!(self.profile)));
            }
            Extra::ProfileDelete { profile_id } => {
                self.delete(&profile_id)?;
                return Ok(ok(Value::Null));
            }
            Extra::ProfilePatch { profile_id, patch } => {
                return self
                    .edit_profile(profile_id, |p| {
                        let next: Profile = patched(p, patch)?;
                        if next.id != p.id || next.is_global != p.is_global {
                            return Err("profile id and global role are immutable".into());
                        }
                        if next.name.trim().is_empty() || next.name.len() > 256 {
                            return Err("invalid profile name".into());
                        }
                        validate_audio(&next.audio_to_haptics)?;
                        *p = next;
                        Ok(())
                    })
                    .map(ok);
            }
            Extra::ProfileApplyDesktopPreset { profile_id } => {
                return self
                    .edit_profile(profile_id, |p| {
                        p.keyboard_preset = KeyboardConfig::desktop_default();
                        p.touchpad.mode = TouchpadMode::Mouse;
                        p.touchpad.tap_to_click = true;
                        p.touchpad.two_finger_scroll = true;
                        Ok(())
                    })
                    .map(ok);
            }
            Extra::ProfileClearKeyboardPreset { profile_id } => {
                return self
                    .edit_profile(profile_id, |p| {
                        p.keyboard_preset = KeyboardConfig::default();
                        Ok(())
                    })
                    .map(ok);
            }
            Extra::ProfileReset { profile_id } => {
                return self
                    .edit_profile(profile_id, |p| {
                        p.reset_parameters();
                        Ok(())
                    })
                    .map(ok);
            }
            Extra::CalibrateGyro { reset, profile_id } => {
                let bias = if reset == Some(true) {
                    [0.0; 3]
                } else if self.stationary.len() >= 32 || (self.mock && !self.stationary.is_empty())
                {
                    let mut cal = GyroCalibration::default();
                    for &v in &self.stationary {
                        cal.push(v);
                    }
                    cal.bias().unwrap()
                } else {
                    return Err("hold controller still for 32 full gyro samples".into());
                };
                self.edit_profile(profile_id, |p| {
                    p.gyro.bias = bias;
                    Ok(())
                })?;
                self.action("gyro bias updated");
                return Ok(ok(json!({"bias":bias})));
            }
            Extra::GetSystemHealth => return Ok(ok(self.system_health())),
            Extra::GetDiagnosticsReport => return Ok(ok(json!({"report":self.diagnostics()}))),
            Extra::GetOpsLog { limit } => {
                return Ok(ok(json!(
                    self.recent(limit.unwrap_or(LOG_CAPACITY))
                        .collect::<Vec<_>>()
                )));
            }
            Extra::ClearOpsLog => {
                self.history.clear();
                return Ok(ok(json!([])));
            }
            Extra::PollInfo => return Ok(ok(self.poll_info())),
            Extra::SetUsbPolling { enabled } => {
                if self.mock {
                    self.mock_jspoll = enabled;
                } else {
                    if self.poll_job.is_some() {
                        return Err("USB polling change already in progress".into());
                    }
                    // Polkit may wait for interaction. Never block the IPC executor.
                    self.poll_job = Some(
                        std::thread::Builder::new()
                            .name("usb-poll".into())
                            .spawn(move || crate::overclock::set_jspoll(enabled))
                            .map_err(|e| e.to_string())?,
                    );
                    self.poll_error = None;
                }
                return Ok(ok(self.poll_info()));
            }
            Extra::ClearGlobalTriggers => {
                self.send(Update::Global(None))?;
                self.global = None;
                self.state_revision += 1;
                return Ok(ok(Value::Null));
            }
            Extra::GetBtDebug => {
                let Some(IpcEvent::BtDebug(data)) = self.event(Topic::BtDebug) else {
                    unreachable!()
                };
                return Ok(json!({"id":id,"status":"ok","data":data}));
            }
            Extra::MuteTarget { target } => {
                self.set_mic(target, None)?;
                return Ok(ok(json!({"muted":self.muted})));
            }
            Extra::AudioRoute { headset } => {
                self.bus
                    .audio
                    .headset
                    .store(headset, std::sync::atomic::Ordering::Release);
                return Ok(json!(IpcResponse::Ok { id }));
            }
            Extra::ProfileList => {
                let profiles: Vec<_> = self.store.profiles.iter().map(|p| {
                    let p = if p.id == self.profile.id { &self.profile } else { p };
                    json!({
                        "id": p.id, "name": p.name, "wired_mode": p.wired_mode, "bt_mode": p.bt_mode,
                        "rumble_percent": p.rumble_percent, "speaker_volume": p.speaker_volume,
                        "is_global": p.is_global, "foreground_only": p.foreground_only,
                        "steam_app_ids": p.steam_app_ids, "niri_app_ids": p.niri_app_ids, "process_names": p.process_names
                    })
                }).collect();
                let response = json!({"id":id,"status":"ok","profiles":profiles,"data":profiles});
                encode_line(&response).map_err(|e| e.to_string())?;
                return Ok(response);
            }
            Extra::SpeakerTest { duration_ms } => {
                self.test(None, duration_ms)?;
                return Ok(json!({"id":id,"status":"ok"}));
            }
            Extra::MockButton { button, down } => {
                Injection::Button(mock::button(&button).ok_or("unknown mock button")?, down)
            }
            Extra::MockStick { stick, x, y } => Injection::Stick(stick, x, y),
            Extra::MockTransport { transport } => Injection::Transport(match transport {
                Transport::Usb => Link::Usb,
                Transport::Bluetooth => Link::Bluetooth,
            }),
            Extra::MockRadial { open } => Injection::Radial(open),
            Extra::MockBt { report } => Injection::Packet(match report {
                0x31 => 0,
                0x32 => 1,
                0x36 => 2,
                0xd4 => 3,
                _ => return Err("unknown BT report".into()),
            }),
        };
        if !self.mock {
            return Err("mock injection requires --mock".into());
        }
        self.send(Update::Inject(inject))?;
        Ok(json!({"id":id,"status":"ok"}))
    }

    pub fn request(&mut self, id: u64, mut value: Value) -> Result<Value> {
        self.drain();
        if value["op"] == "set_mic_mute" && value.get("target").is_none() {
            value["target"] = json!(self.target);
        }
        if let Ok(extra) = Extra::deserialize(&value) {
            return self.extra(id, extra);
        }
        let request = serde_json::from_value::<IpcEnvelope>(value)
            .map_err(|e| e.to_string())?
            .request;
        let mut p = self.profile.clone();
        match request {
            IpcRequest::GetState => {
                let mut result = json!(IpcResponse::State {
                    id,
                    data: self.state()
                });
                // Optional fields for the CLI, ignored by older v1 readers.
                self.add_control_meta(&mut result["data"]);
                result["data"]["poll_info"] = self.poll_info();
                result["data"]["global_triggers"] = json!(self.global);
                result["data"]["rumble_percent"] = p.rumble_percent.into();
                result["data"]["speaker_volume"] = p.speaker_volume.into();
                return Ok(result);
            }
            IpcRequest::Subscribe { .. } => {
                return Err("subscription requires connection context".into());
            }
            IpcRequest::SetMode { mode, transport } => {
                let t = match transport {
                    ModeTransport::Auto => self.link(),
                    ModeTransport::Usb => Link::Usb,
                    ModeTransport::Bluetooth => Link::Bluetooth,
                };
                p.set_mode(t, mode);
                self.persist(p)?;
                self.action(format!("mode {t:?}: {mode:?}"));
            }
            IpcRequest::SetPaused { paused } => {
                self.send(Update::Pause(paused))?;
                self.paused = paused;
                self.action(if paused { "pause" } else { "resume" });
            }
            IpcRequest::SetHidePhysical { enabled } => {
                self.send(Update::Hide(enabled))?;
                self.hide = enabled;
                self.action(format!("hide_physical: {enabled}"));
            }
            IpcRequest::SetRumble { percent } => {
                if percent > 100 {
                    return Err("invalid rumble percentage".into());
                }
                p.rumble_percent = percent;
                self.persist(p)?;
            }
            IpcRequest::SetSpeakerVolume { percent } => {
                if percent > 100 {
                    return Err("invalid speaker percentage".into());
                }
                p.speaker_volume = percent as i8;
                self.persist(p)?;
            }
            IpcRequest::SetMicMute { muted, target } => self.set_mic(target, Some(muted))?,
            IpcRequest::SetAudioToHaptics { config } => {
                validate_audio(&config)?;
                p.audio_to_haptics = config;
                self.persist(p)?;
            }
            IpcRequest::SetTriggers {
                scope,
                sync,
                left,
                right,
            } => {
                let triggers = AdaptiveTriggerProfile {
                    sync,
                    left: effect(left),
                    right: effect(right),
                };
                match scope {
                    TriggerScope::Global => {
                        self.send(Update::Global(Some(triggers)))?;
                        self.global = Some(triggers);
                        self.state_revision += 1;
                    }
                    TriggerScope::Profile => {
                        let mut editing = self.lookup(None)?.clone();
                        editing.adaptive_triggers = triggers;
                        self.persist(editing)?;
                    }
                }
                self.action(format!("trigger preset: {scope:?}, sync={sync}"));
            }
            IpcRequest::TriggerTest { kind, duration_ms } => self.test(Some(kind), duration_ms)?,
            IpcRequest::ProfileSaveForForeground { name } => self.save_foreground(name)?,
            IpcRequest::ProfileUpsert { profile: v } => {
                if v.id.is_empty()
                    || v.id.len() > 256
                    || v.name.is_empty()
                    || v.name.len() > 256
                    || v.rumble_percent > 100
                    || !(-1..=100).contains(&v.speaker_volume)
                {
                    return Err("invalid profile".into());
                }
                let existing = self
                    .store
                    .profiles
                    .iter()
                    .find(|p| p.id == v.id)
                    .cloned()
                    .unwrap_or_default();
                self.persist(Profile {
                    id: v.id,
                    name: v.name,
                    is_global: v.is_global,
                    steam_app_ids: v.steam_app_ids,
                    niri_app_ids: v.niri_app_ids,
                    process_names: v.process_names,
                    foreground_only: v.foreground_only,
                    wired_mode: v.wired_mode,
                    bt_mode: v.bt_mode,
                    rumble_percent: v.rumble_percent,
                    speaker_volume: v.speaker_volume,
                    audio_to_haptics: v.audio_to_haptics,
                    adaptive_triggers: AdaptiveTriggerProfile {
                        sync: v.sync,
                        left: effect(v.left),
                        right: effect(v.right),
                    },
                    ..existing
                })?;
            }
            IpcRequest::RadialAction { action } => match action {
                RadialAction::Open | RadialAction::Close => self.send(Update::Inject(
                    Injection::Radial(action == RadialAction::Open),
                ))?,
                RadialAction::TogglePause => {
                    self.send(Update::Pause(!self.paused))?;
                    self.paused = !self.paused;
                    self.action(if self.paused { "pause" } else { "resume" });
                }
                RadialAction::ToggleHidePhysical => {
                    self.send(Update::Hide(!self.hide))?;
                    self.hide = !self.hide;
                    self.action(format!("hide_physical: {}", self.hide));
                }
                RadialAction::SaveForForeground => {
                    self.save_radial(self.radial.highlighted_sector, self.link())?
                }
                RadialAction::QuickRemap => self.quick_remap(),
                RadialAction::Confirm => {
                    let mode =
                        sector_mode(self.radial.highlighted_sector).ok_or("no selected sector")?;
                    let t = self.link();
                    p.set_mode(t, mode);
                    self.persist(p)?;
                    self.action(format!("mode {t:?}: {mode:?}"));
                    self.send(Update::Inject(Injection::Radial(false)))?;
                }
            },
        }
        Ok(json!(IpcResponse::Ok { id }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::{NoAudio, NoForeground};

    #[test]
    fn steam_focus_switches_profile_and_restores_persisted_global_mode() {
        struct Focus(Option<ForegroundAppInfo>);
        impl ForegroundMonitor for Focus {
            fn current(&self) -> Option<ForegroundAppInfo> {
                self.0.clone()
            }
        }
        let mut store = ProfileStore::default();
        store.profiles.push(Profile {
            id: "game".into(),
            is_global: false,
            steam_app_ids: vec![23],
            foreground_only: true,
            wired_mode: OutputMode::Xbox360,
            ..Profile::default()
        });
        let mut hub = Control::new(
            Arc::default(),
            false,
            store,
            None,
            Box::new(NoAudio),
            Box::new(Focus(Some(ForegroundAppInfo {
                source: ForegroundSource::Steam,
                app_id: "steam:23".into(),
                title: "Demo".into(),
                pid: Some(42),
            }))),
        )
        .unwrap();
        hub.request(
            1,
            json!({"id":1,"op":"set_mode","mode":"keyboard","transport":"usb"}),
        )
        .unwrap();
        hub.save_settings(AppSettings {
            auto_switch: false,
            ..AppSettings::default()
        })
        .unwrap();
        hub.follow_focus().unwrap();
        assert_eq!(hub.state().wired_mode, OutputMode::Keyboard);
        hub.save_settings(AppSettings::default()).unwrap();
        assert_eq!(hub.state().wired_mode, OutputMode::Xbox360);
        hub.foreground = Box::new(NoForeground);
        hub.follow_focus().unwrap();
        assert_eq!(hub.state().wired_mode, OutputMode::Keyboard);
    }

    #[test]
    fn speaker_test_rejects_bt_without_opus() {
        let mut hub = control();
        hub.bus.audio.connect(crate::audio::BT);
        hub.bus.audio.opus_available.store(false, Ordering::Release);
        assert!(
            hub.request(1, json!({"op":"speaker_test","duration_ms":100}))
                .unwrap_err()
                .contains("Opus")
        );
        assert!(hub.bus.audio.tests.is_empty());
        assert!(hub.bus.commands.is_empty());
    }

    #[test]
    fn endpoint_status_tracks_real_mode_not_requested_profile() {
        let mut hub = control();
        hub.request(
            1,
            json!({"id":1,"op":"set_mode","mode":"xbox360","transport":"auto"}),
        )
        .unwrap();
        assert_eq!(hub.state().effective_mode, OutputMode::Xbox360);
        hub.diag.virtual_failed = true;
        hub.diag.effective_mode = Some(OutputMode::Direct);
        assert_eq!(hub.state().effective_mode, OutputMode::Direct);
        hub.diag.virtual_failed = false;
        hub.diag.auxiliary_failed = true;
        hub.diag.effective_mode = Some(OutputMode::Xbox360);
        let state = hub.state();
        assert_eq!(state.effective_mode, OutputMode::Xbox360);
        assert!(
            state
                .health_warnings
                .iter()
                .any(|w| w.contains("Auxiliary"))
        );
    }

    fn control() -> Control {
        Control::new(
            Arc::default(),
            false,
            ProfileStore::default(),
            None,
            Box::new(NoAudio),
            Box::new(NoForeground),
        )
        .unwrap()
    }

    #[test]
    fn xbox_impulse_strength_is_live_but_persona_switch_is_not() {
        let legacy: Profile = serde_json::from_value(json!({})).unwrap();
        assert!(legacy.xbox_impulse_triggers);
        assert_eq!(legacy.xbox_impulse_strength, 100);
        let mut hub = control();
        let strength = |v| json!({"op":"profile_patch","patch":{"xbox_impulse_strength":v}});
        assert!(hub.request(1, strength(101)).is_err());
        hub.request(2, strength(0)).unwrap();
        assert!(
            matches!(hub.bus.commands.pop(), Some(Update::LiveParams(p)) if p.xbox_impulse_strength == 0)
        );
        hub.request(
            3,
            json!({"op":"profile_patch","patch":{"xbox_impulse_triggers":false}}),
        )
        .unwrap();
        assert!(
            matches!(hub.bus.commands.pop(), Some(Update::Profile(p)) if !p.xbox_impulse_triggers && p.xbox_impulse_strength == 0)
        );
    }

    #[test]
    fn hot_settings_gate_mic_independently_and_keep_radial_override_after_edits() {
        use dualfusion_core::radial::RadialTrigger;
        let mut hub = control();
        let bus = hub.bus.clone();
        bus.audio.mic_streaming.store(true, Ordering::Release);
        assert!(bus.audio.mic_enabled());
        hub.save_settings(AppSettings {
            allow_bt_mic: false,
            bt_audio_headset: true,
            radial_trigger: RadialTrigger::L1R1Options,
            ..Default::default()
        })
        .unwrap();
        assert!(!bus.audio.mic_enabled());
        assert!(!bus.audio.muted.load(Ordering::Acquire));
        assert!(bus.audio.headset.load(Ordering::Acquire));
        hub.request(
            1,
            json!({"op":"profile_patch","patch":{"swap_sticks":true}}),
        )
        .unwrap();
        assert!(matches!(
            bus.commands.pop(),
            Some(Update::Radial(RadialTrigger::L1R1Options, _, _))
        ));
        let Some(Update::Profile(p)) = bus.commands.pop() else {
            panic!("missing profile update")
        };
        assert_eq!(p.radial_trigger, RadialTrigger::L1R1Options);
        assert!(p.swap_sticks);
        hub.save_settings(AppSettings::default()).unwrap();
        assert!(bus.audio.mic_enabled());
        assert!(!bus.audio.headset.load(Ordering::Acquire));
    }

    #[test]
    fn gyro_requires_full_report_and_persists_raw_counts_to_worker() {
        let mut hub = control();
        let sample = json!({"op":"calibrate_gyro"});
        assert!(hub.request(1, sample.clone()).is_err());
        hub.id = Some(mock::Mock::default().id);
        hub.raw.gyro = [-18, 27, 9];
        hub.raw.is_basic_bt = true;
        assert!(hub.request(1, sample.clone()).is_err());
        hub.raw.is_basic_bt = false;
        assert!(hub.request(1, sample.clone()).is_err());
        for i in 0..32 {
            hub.raw.gyro = [-18, if i % 2 == 0 { 26 } else { 28 }, 9];
            hub.gyro_sample(hub.raw);
        }
        hub.request(1, sample).unwrap();
        let Some(Update::Profile(active)) = hub.bus.commands.pop() else {
            panic!("missing calibration")
        };
        assert_eq!(active.gyro.bias, [-18.0, 27.0, 9.0]);
        assert_eq!(active.gyro.bias, hub.store.profiles[0].gyro.bias);
        hub.request(1, json!({"op":"calibrate_gyro","reset":true}))
            .unwrap();
        assert_eq!(hub.profile.gyro.bias, [0.0; 3]);
    }

    #[test]
    fn focus_mru_editing_and_radial_save_preserve_identity() {
        struct Focus(ForegroundAppInfo);
        impl ForegroundMonitor for Focus {
            fn current(&self) -> Option<ForegroundAppInfo> {
                Some(self.0.clone())
            }
        }
        let app = |name: &str| ForegroundAppInfo {
            source: ForegroundSource::Niri,
            app_id: name.into(),
            title: name.into(),
            pid: None,
        };
        let mut hub = control();
        hub.residents = vec![app("one"), app("two")];
        for name in ["one", "two"] {
            hub.foreground = Box::new(Focus(app(name)));
            hub.persist(Profile {
                id: name.into(),
                name: name.into(),
                is_global: false,
                foreground_only: false,
                niri_app_ids: vec![name.into(), format!("{name}.extra")],
                process_names: vec!["game".into()],
                ..Default::default()
            })
            .unwrap();
            assert_eq!(hub.profile.id, name);
        }
        hub.foreground = Box::new(Focus(app("menu")));
        hub.follow_focus().unwrap();
        assert_eq!(hub.profile.id, "two");
        assert_eq!(hub.state().editing_profile_id.as_deref(), Some("global"));
        hub.request(
            1,
            json!({"op":"profile_patch","patch":{"rumble_percent":31}}),
        )
        .unwrap();
        assert_eq!(hub.profile.rumble_percent, 100);
        assert_eq!(hub.lookup(Some("global")).unwrap().rumble_percent, 31);
        hub.radial_app = Some(FocusedApp {
            window: app("one"),
            steam_id: None,
        });
        hub.save_radial(RadialSector::Ds4, Link::Usb).unwrap();
        let saved = hub.lookup(Some("one")).unwrap();
        assert_eq!(saved.name, "one");
        assert!(!saved.foreground_only);
        assert_eq!(saved.niri_app_ids, ["one", "one.extra"]);
        assert_eq!(saved.process_names, ["game"]);
        assert_eq!(saved.wired_mode, OutputMode::Ds4);
        hub.residents.pop();
        hub.follow_focus().unwrap();
        assert_eq!(hub.profile.id, "one");
    }

    #[test]
    fn steam_and_niri_foreground_only_rules_match_the_same_window() {
        struct Focus;
        impl ForegroundMonitor for Focus {
            fn current(&self) -> Option<ForegroundAppInfo> {
                Some(ForegroundAppInfo {
                    source: ForegroundSource::Niri,
                    app_id: "game.window".into(),
                    title: "Game".into(),
                    pid: Some(42),
                })
            }
        }
        let mut hub = control();
        hub.foreground = Box::new(Focus);
        hub.residents.push(ForegroundAppInfo {
            source: ForegroundSource::Steam,
            app_id: "steam:123".into(),
            title: "Steam".into(),
            pid: Some(42),
        });
        let focused = hub.focused_app().unwrap();
        assert_eq!(focused.identity().niri_app_id, Some("game.window"));
        assert_eq!(focused.identity().steam_app_id, Some(123));
        assert_eq!(hub.state().foreground.unwrap().app_id, "steam:123");
        hub.store.profiles.push(Profile {
            id: "game".into(),
            is_global: false,
            foreground_only: true,
            niri_app_ids: vec!["game.window".into()],
            ..Default::default()
        });
        hub.follow_focus().unwrap();
        assert_eq!(hub.profile.id, "game");
        hub.store.profiles[1].niri_app_ids.clear();
        hub.store.profiles[1].steam_app_ids = vec![123];
        hub.follow_focus().unwrap();
        assert_eq!(hub.profile.id, "game");
        hub.residents[0].pid = Some(43);
        hub.follow_focus().unwrap();
        assert_eq!(hub.profile.id, "global");
    }

    #[test]
    fn appearance_only_settings_do_not_override_profile_radial() {
        let mut hub = control();
        hub.profile.radial_trigger = dualfusion_core::radial::RadialTrigger::Disabled;
        hub.request(
            1,
            json!({"op":"set_app_settings","patch":{"language":"en"}}),
        )
        .unwrap();
        assert!(!hub.override_radial);
        assert!(hub.bus.commands.is_empty());
        assert_eq!(
            hub.worker_profile().radial_trigger,
            hub.profile.radial_trigger
        );
    }

    #[test]
    fn profile_triggers_follow_editing_not_foreground_and_apply_when_active() {
        let mut hub = control();
        let request = json!({"id":1,"op":"set_triggers","scope":"profile","sync":false,
            "left":{"mode":"feedback","position":3,"strength":5},"right":{"mode":"off"}});
        let game = Profile {
            id: "game".into(),
            is_global: false,
            ..Default::default()
        };
        hub.store.profiles.push(game.clone());
        hub.select(game).unwrap();
        assert!(matches!(hub.bus.commands.pop(), Some(Update::Profile(_))));
        hub.request(1, request.clone()).unwrap();
        let pair = hub.lookup(None).unwrap().adaptive_triggers;
        assert_eq!(
            pair.left,
            Effect::Feedback {
                start_pos: 3,
                force: 5
            }
        );
        assert_eq!(pair.right, Effect::Off);
        assert_eq!(
            hub.profile.adaptive_triggers,
            AdaptiveTriggerProfile::default()
        );
        assert_eq!(
            hub.store.profiles[1].adaptive_triggers,
            AdaptiveTriggerProfile::default()
        );
        assert!(hub.bus.commands.is_empty());
        hub.editing = "game".into();
        hub.request(1, request).unwrap();
        assert_eq!(hub.profile.adaptive_triggers, pair);
        assert!(
            matches!(hub.bus.commands.pop(),Some(Update::LiveParams(live)) if live.adaptive_triggers==pair)
        );
    }

    #[test]
    fn mic_binding_reads_and_explicit_writes_require_matching_readback() {
        struct Mic;
        impl AudioBridge for Mic {
            fn configure(&mut self, _: &AudioToHapticsConfig, _: i8) {}
            fn mic(&mut self, target: &MuteTarget, desired: Option<bool>) -> Result<bool> {
                assert_eq!(*target, MuteTarget::DefaultSystemMic);
                match desired {
                    None => Ok(false),
                    Some(true) => Ok(true),
                    Some(false) => Ok(true), // node did not accept unmute
                }
            }
            fn test(&mut self, _: Option<TestKind>, _: u32) -> bool {
                false
            }
        }
        let mut hub = control();
        hub.audio = Box::new(Mic);
        hub.bus.audio.muted.store(true, Ordering::Release);
        let write = |muted: bool| json!({"id":1,"op":"set_mic_mute","target":"default_system_mic","muted":muted});
        hub.request(1, write(true)).unwrap();
        assert!(hub.muted);
        assert_eq!(hub.target, MuteTarget::DefaultSystemMic);
        assert!(matches!(hub.bus.commands.pop(), Some(Update::Mute(true))));
        assert!(hub.request(1, write(false)).is_err());
        assert!(hub.muted);
        assert!(hub.bus.commands.is_empty());
        let read = hub
            .request(1, json!({"op":"mute_target","target":"default_system_mic"}))
            .unwrap();
        assert_eq!(read["data"]["muted"], false);
        assert!(matches!(hub.bus.commands.pop(), Some(Update::Mute(false))));
    }

    #[test]
    fn stale_actions_cannot_change_another_profile() {
        let mut hub = control();
        hub.select(Profile {
            id: "new".into(),
            ..Default::default()
        })
        .unwrap();
        hub.bus.actions.force_push(crate::worker::Action {
            epoch: 0,
            transport: Link::Usb,
            sector: RadialSector::None,
            tap: false,
            changes: dualfusion_core::radial::RadialChanges {
                slider: Some((SliderTarget::Rumble, 0.0)),
                confirm: Some(OutputMode::Keyboard),
                ..Default::default()
            },
        });
        hub.drain();
        assert_eq!(hub.profile.rumble_percent, 100);
        assert_eq!(hub.profile.wired_mode, OutputMode::Direct);
    }

    #[test]
    fn history_bounds_and_diagnostics_redact_input_frames() {
        let mut hub = control();
        for i in 0..=LOG_CAPACITY {
            hub.action(format!("action {i}"));
        }
        assert_eq!(hub.history.len(), LOG_CAPACITY);
        assert_eq!(hub.history[0].mapped_output, "action 1");
        assert_eq!(hub.recent(0).count(), 0);
        hub.record(OpsLogEntry {
            timestamp_us: 42,
            raw_input: "private input".into(),
            mapped_output: "private mapping".into(),
        });
        let report = hub.diagnostics();
        assert_eq!(
            report.lines().filter(|line| line.contains(" us: ")).count(),
            20
        );
        assert!(!report.contains("private"));
        assert!(report.contains("42 us: controller frame [redacted]"));
    }

    #[test]
    fn real_mode_rejects_mock_extensions_before_enqueueing() {
        let bus = Arc::new(Bus::default());
        let mut hub = Control::new(
            bus.clone(),
            false,
            ProfileStore::default(),
            None,
            Box::new(NoAudio),
            Box::new(NoForeground),
        )
        .unwrap();
        for operation in [
            json!({"id":1,"op":"mock_button","button":"mute","down":true}),
            json!({"id":1,"op":"mock_stick","stick":"right","x":0,"y":128}),
            json!({"id":1,"op":"mock_radial","open":true}),
            json!({"id":1,"op":"mock_transport","transport":"bluetooth"}),
            json!({"id":1,"op":"mock_bt","report":49}),
        ] {
            assert!(hub.request(1, operation).unwrap_err().contains("--mock"));
        }
        assert!(bus.commands.is_empty());
    }
}
