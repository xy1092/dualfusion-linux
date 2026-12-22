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
    mapping::KeyboardConfig,
    profiles::{AdaptiveTriggerProfile, AppIdentity},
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
    path::{Path, PathBuf},
    sync::{Arc, atomic::Ordering},
    time::Instant,
};
use tokio::sync::broadcast;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Extra {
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

fn validate_audio(config: &AudioToHapticsConfig) -> Result<()> {
    if !config.gain.is_finite()
        || config.gain < 0.0
        || !(80..=300).contains(&config.lowpass_hz)
        || !(0.0..=1.0).contains(&config.threshold)
        || config.highpass_hz.is_some_and(|hz| hz >= config.lowpass_hz)
        || config
            .stereo_separation
            .is_some_and(|s| !(0.0..=1.0).contains(&s))
    {
        return Err("invalid audio parameters".into());
    }
    Ok(())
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

pub struct Control {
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
            override_radial: settings.is_some(),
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

    fn follow_focus(&mut self, apps: &[ForegroundAppInfo]) -> Result<()> {
        fn identity(a: &ForegroundAppInfo) -> AppIdentity<'_> {
            AppIdentity {
                steam_app_id: (a.source == ForegroundSource::Steam)
                    .then(|| a.app_id.trim_start_matches("steam:").parse().ok())
                    .flatten(),
                niri_app_id: (a.source == ForegroundSource::Niri).then_some(&a.app_id),
                process_name: (a.source == ForegroundSource::Proc).then_some(&a.app_id),
            }
        }
        if !self.settings.auto_switch {
            return Ok(());
        }
        let foreground = self.foreground.current();
        let focus = foreground.as_ref().map(identity);
        let residents = apps.iter().map(identity).collect::<Vec<_>>();
        if let Some(p) = self.store.resolve(focus.as_ref(), &residents)
            && p.id != self.profile.id
        {
            self.select(p.clone())?;
        }
        Ok(())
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
        if let Some(apps) = self.foreground.changes()
            && let Err(e) = self.follow_focus(&apps)
        {
            self.warning = Some(e);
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
                self.id = s.id;
            }
            if let SampleTime::Frame(time) = s.time {
                self.polling.record(time);
            }
            self.raw = s.raw;
            self.diag = s.diag;
            if let Some(log) = s.log {
                self.record(log.to_ipc());
                let _ = self.logs.send(log);
            }
            if let Some(w) = s.wheel {
                self.radial.open = w.open;
                self.radial.highlighted_sector = w.sector;
                self.radial.right_stick_angle_deg = w.angle;
                self.radial.right_stick_magnitude = w.magnitude;
                if w.open {
                    self.radial.slider_target = w.target;
                }
                self.radial.slider_value = w.value;
                self.radial.battery = self.battery();
            } else {
                self.radial.open = false;
                self.radial.battery = None;
            }
            if s.tap && self.mock {
                self.muted = !self.muted;
                self.audio.mute(&self.target, self.muted);
            }
            let a = s.actions;
            self.paused ^= a.toggle_pause;
            self.hide ^= a.toggle_hide;
            if a.toggle_pause {
                self.action(if self.paused { "pause" } else { "resume" });
            }
            if a.toggle_hide {
                self.action(format!("hide_physical: {}", self.hide));
            }
            if let Some(mode) = a.confirm {
                self.profile.set_mode(self.link(), mode);
                self.action(format!("mode: {mode:?}"));
            }
            if let Some((target, value)) = a.slider {
                match target {
                    SliderTarget::Rumble => self.profile.rumble_percent = value.round() as u8,
                    SliderTarget::SpeakerVol => self.profile.speaker_volume = value.round() as i8,
                    SliderTarget::A2hGain => self.profile.audio_to_haptics.gain = value,
                }
                self.audio
                    .configure(&self.profile.audio_to_haptics, self.profile.speaker_volume);
            }
            if a.save_foreground
                && let Err(e) = self.save_foreground("Foreground".into())
            {
                self.warning = Some(e);
            }
            if a.quick_remap {
                self.warning = Some("Quick remap requested".into());
            }
        }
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
            editing_profile_id: Some(p.id.clone()),
            wired_mode: p.wired_mode,
            bt_mode: p.bt_mode,
            effective_mode: if self.mock {
                p.mode(self.link())
            } else {
                self.diag.effective_mode.unwrap_or(OutputMode::Direct)
            },
            paused: self.paused,
            hide_physical: self.hide,
            polling,
            muted: self.muted,
            mute_target: self.target.clone(),
            foreground: self.foreground.current(),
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
        let update = !self.override_radial
            || settings.radial_trigger != self.settings.radial_trigger
            || settings.radial_anchor != self.settings.radial_anchor
            || settings.slider_target != self.settings.slider_target;
        if update {
            self.check_capacity()?;
        }
        if let Some(dir) = &self.directory {
            settings.save(dir).map_err(|e| e.to_string())?;
        }
        self.settings = settings;
        self.override_radial = true;
        self.configure_audio();
        if update {
            self.send(Update::Radial(
                self.settings.radial_trigger,
                self.settings.radial_anchor,
                self.settings.slider_target,
            ))?;
            self.sync_radial();
        }
        self.action("app settings updated");
        Ok(json!(self.settings))
    }

    fn apply(&mut self, profile: Profile) -> Result<()> {
        self.send(Update::Profile(Box::new(self.effective(&profile))))?;
        self.profile = profile;
        self.radial.open = false;
        self.radial.highlighted_sector = RadialSector::None;
        self.sync_radial();
        self.audio
            .configure(&self.profile.audio_to_haptics, self.profile.speaker_volume);
        Ok(())
    }

    fn lookup(&self, id: Option<&str>) -> Result<&Profile> {
        match id {
            Some(id) if id != self.profile.id => self
                .store
                .profiles
                .iter()
                .find(|p| p.id == id)
                .ok_or_else(|| "unknown profile".into()),
            _ => Ok(&self.profile),
        }
    }

    fn select(&mut self, profile: Profile) -> Result<()> {
        let previous = self.profile.clone();
        self.apply(profile)?;
        // Preserve unsaved mode/slider changes across manual and automatic switches.
        if let Some(last) = self.store.profiles.iter_mut().find(|p| p.id == previous.id) {
            *last = previous;
        }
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
        }
        self.store = next;
        Ok(())
    }

    fn persist(&mut self, profile: Profile) -> Result<()> {
        let mut next = self.store.clone();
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
        let app = self
            .foreground
            .current()
            .ok_or("no foreground application")?;
        let mut p = self.profile.clone();
        p.name = name;
        p.id = format!("fg:{}", app.app_id);
        p.is_global = false;
        p.foreground_only = true;
        p.steam_app_ids.clear();
        p.niri_app_ids.clear();
        p.process_names.clear();
        match app.source {
            ForegroundSource::Niri => p.niri_app_ids.push(app.app_id),
            ForegroundSource::Steam => p.steam_app_ids.push(
                app.app_id
                    .trim_start_matches("steam:")
                    .parse()
                    .map_err(|_| "invalid Steam id")?,
            ),
            ForegroundSource::Proc => p.process_names.push(app.app_id),
        }
        self.persist(p)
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
        fn accessible(path: &Path, mode: i32) -> bool {
            let Ok(path) = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()) else {
                return false;
            };
            // SAFETY: the path is NUL-terminated and lives through access(2).
            unsafe { libc::access(path.as_ptr(), mode) == 0 }
        }
        let helper = env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .chain([PathBuf::from("/run/wrappers/bin")])
            .map(|dir| dir.join("dualfusion-acl-helper"))
            .any(|path| path.is_file() && accessible(&path, libc::X_OK));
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
            "uhid_accessible": accessible(Path::new("/dev/uhid"), libc::R_OK | libc::W_OK),
            "uinput_accessible": accessible(Path::new("/dev/uinput"), libc::R_OK | libc::W_OK),
            "hidraw_count": hidraw_count,
            "acl_helper_present": helper,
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
            Extra::GetAppSettings => return Ok(ok(json!(self.settings))),
            Extra::SetAppSettings { patch } => {
                let settings = patched(&self.settings, patch)?;
                return self.save_settings(settings).map(ok);
            }
            Extra::ResetAppSettings => return self.save_settings(AppSettings::default()).map(ok),
            Extra::ProfileGet { profile_id } => {
                return Ok(ok(json!(self.lookup(profile_id.as_deref())?)));
            }
            Extra::ProfileSelect { profile_id } => {
                self.select(self.lookup(Some(&profile_id))?.clone())?;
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
            Extra::CalibrateGyro { reset } => {
                let bias = if reset == Some(true) {
                    [0.0; 3]
                } else if self.id.is_some() && !self.raw.is_basic_bt {
                    self.raw.gyro.map(f32::from)
                } else {
                    return Err(
                        "no full gyro sample; connect a controller and hold it still".into(),
                    );
                };
                let mut p = self.profile.clone();
                p.gyro.bias = bias;
                self.persist(p)?;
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
                return Ok(ok(Value::Null));
            }
            Extra::GetBtDebug => {
                let Some(IpcEvent::BtDebug(data)) = self.event(Topic::BtDebug) else {
                    unreachable!()
                };
                return Ok(json!({"id":id,"status":"ok","data":data}));
            }
            Extra::MuteTarget { target } => {
                if let MuteTarget::NamedTarget(name) = &target
                    && (name.is_empty()
                        || name.starts_with('@')
                        || name.len() >= 512
                        || name.contains('\0'))
                {
                    return Err("invalid PipeWire node name".into());
                }
                self.audio.bind(&target);
                self.target = target;
                return Ok(json!(IpcResponse::Ok { id }));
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
                return Ok(json!({"id":id,"status":"ok","profiles":profiles,"data":profiles}));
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
                self.send(Update::Mode(t, mode))?;
                self.profile.set_mode(t, mode);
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
                self.apply(p)?;
            }
            IpcRequest::SetSpeakerVolume { percent } => {
                if percent > 100 {
                    return Err("invalid speaker percentage".into());
                }
                p.speaker_volume = percent as i8;
                self.apply(p)?;
            }
            IpcRequest::SetMicMute { muted, target } => {
                if let MuteTarget::NamedTarget(name) = &target
                    && (name.is_empty()
                        || name.starts_with('@')
                        || name.len() >= 512
                        || name.contains('\0'))
                {
                    return Err("invalid PipeWire node name".into());
                }
                self.send(Update::Mute(muted))?;
                self.muted = muted;
                self.target = target;
                self.audio.mute(&self.target, muted);
            }
            IpcRequest::SetAudioToHaptics { config } => {
                validate_audio(&config)?;
                p.audio_to_haptics = config;
                self.apply(p)?;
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
                    }
                    TriggerScope::Profile => {
                        p.adaptive_triggers = triggers;
                        self.apply(p)?;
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
                RadialAction::SaveForForeground => self.save_foreground("Foreground".into())?,
                RadialAction::QuickRemap => self.warning = Some("Quick remap requested".into()),
                RadialAction::Confirm => {
                    let mode = match self.radial.highlighted_sector {
                        RadialSector::Xbox360 => OutputMode::Xbox360,
                        RadialSector::Direct => OutputMode::Direct,
                        RadialSector::Ds4 => OutputMode::Ds4,
                        RadialSector::Keyboard => OutputMode::Keyboard,
                        RadialSector::VirtualDs5 => OutputMode::VirtualDs5,
                        RadialSector::None => return Err("no selected sector".into()),
                    };
                    let t = self.link();
                    self.send(Update::Mode(t, mode))?;
                    self.profile.set_mode(t, mode);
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
    fn steam_focus_switches_profile_and_restores_unsaved_global_mode() {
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
        hub.profile.wired_mode = OutputMode::Keyboard;
        hub.save_settings(AppSettings {
            auto_switch: false,
            ..AppSettings::default()
        })
        .unwrap();
        hub.follow_focus(&[]).unwrap();
        assert_eq!(hub.state().wired_mode, OutputMode::Keyboard);
        hub.save_settings(AppSettings::default()).unwrap();
        hub.follow_focus(&[]).unwrap();
        assert_eq!(hub.state().wired_mode, OutputMode::Xbox360);
        hub.foreground = Box::new(NoForeground);
        hub.follow_focus(&[]).unwrap();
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
        hub.profile.wired_mode = OutputMode::Xbox360;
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
