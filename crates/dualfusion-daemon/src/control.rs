//! Non-RT state, profile persistence and serialization of the latest observations.
use crate::{
    devices::Diagnostics,
    linux::hidraw::Identity,
    mock::{self, Injection, Stick},
    traits::{AudioBridge, ForegroundMonitor},
    worker::{Bus, Update},
};
use dualfusion_core::{
    Profile, ProfileStore, RawFrame, Transport as Link,
    profiles::{AdaptiveTriggerProfile, AppIdentity},
    radial::RadialSession,
    telemetry::{LatencyHistogram, OpsFrame},
};
use dualfusion_ipc::*;
use dualfusion_proto::{AdaptiveTriggerEffect as Effect, ControllerModel as Model};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{path::PathBuf, sync::Arc};
use tokio::sync::broadcast;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Extra {
    ProfileList,
    GetBtDebug,
    PollInfo,
    MuteTarget { target: MuteTarget },
    AudioRoute { headset: bool },
    SpeakerTest { duration_ms: u32 },
    MockButton { button: String, down: bool },
    MockStick { stick: Stick, x: u8, y: u8 },
    MockTransport { transport: Transport },
    MockRadial { open: bool },
    MockBt { report: u8 },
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
        Effect::Raw(bytes) => Raw { bytes },
    }
}

pub struct Control {
    pub bus: Arc<Bus>,
    pub logs: broadcast::Sender<OpsFrame>,
    mock: bool,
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
    ) -> Self {
        let profile = store.resolve(None, &[]).cloned().unwrap_or_default();
        audio.configure(&profile.audio_to_haptics, profile.speaker_volume);
        Self {
            bus,
            logs: broadcast::channel(256).0,
            mock,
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
        }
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
        let foreground = self.foreground.current();
        let focus = foreground.as_ref().map(identity);
        let residents = apps.iter().map(identity).collect::<Vec<_>>();
        if let Some(p) = self.store.resolve(focus.as_ref(), &residents)
            && p.id != self.profile.id
        {
            let next = p.clone();
            // Keep runtime changes when switching back without doing file IO.
            if let Some(last) = self
                .store
                .profiles
                .iter_mut()
                .find(|p| p.id == self.profile.id)
            {
                last.clone_from(&self.profile);
            }
            self.apply(next)?;
        }
        Ok(())
    }
    pub fn drain(&mut self) {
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
            if s.id != self.id {
                self.polling = LatencyHistogram::default();
                self.id = s.id;
            }
            if s.id.is_some() {
                self.polling.record(s.time);
            }
            self.raw = s.raw;
            self.diag = s.diag;
            if let Some(log) = s.log {
                let _ = self.logs.send(log);
            }
            if let Some(w) = s.wheel {
                self.radial.open = w.open;
                self.radial.anchor = self.profile.anchor;
                self.radial.highlighted_sector = w.sector;
                self.radial.right_stick_angle_deg = w.angle;
                self.radial.right_stick_magnitude = w.magnitude;
                self.radial.slider_target = w.target;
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
            if let Some(mode) = a.confirm {
                self.profile.set_mode(self.link(), mode);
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
        (self.id.is_some() && !self.raw.is_basic_bt).then_some(BatteryState {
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
            effective_mode: p.mode(self.link()),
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
    fn apply(&mut self, profile: Profile) -> Result<()> {
        self.send(Update::Profile(Box::new(profile.clone())))?;
        self.profile = profile;
        self.audio
            .configure(&self.profile.audio_to_haptics, self.profile.speaker_volume);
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
        if let Some(dir) = &self.directory {
            next.save(dir).map_err(|e| e.to_string())?;
        }
        if profile.id == self.profile.id {
            self.apply(profile)?;
        }
        self.store = next;
        Ok(())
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
        if self.audio.test(kind, duration) {
            return Ok(());
        }
        if kind.is_none() && !self.mock {
            return Err("speaker needs the audio bridge".into());
        }
        self.send(Update::Test(kind, duration))
    }

    fn poll_info(&self) -> Value {
        crate::overclock::report(
            self.diag.usb,
            self.id.is_some_and(|id| id.transport == Link::Usb),
            self.mock,
            &self.polling.snapshot().stats,
        )
    }
    fn extra(&mut self, id: u64, extra: Extra) -> Result<Value> {
        let inject = match extra {
            Extra::PollInfo => return Ok(json!({"id":id,"status":"ok","data":self.poll_info()})),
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
                        "rumble_percent": p.rumble_percent, "speaker_volume": p.speaker_volume
                    })
                }).collect();
                return Ok(json!({"id":id,"status":"ok","profiles":profiles}));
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
            }
            IpcRequest::SetPaused { paused } => {
                self.send(Update::Pause(paused))?;
                self.paused = paused;
            }
            IpcRequest::SetHidePhysical { enabled } => {
                self.send(Update::Hide(enabled))?;
                self.hide = enabled;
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
                        self.send(Update::Global(triggers))?;
                        self.global = Some(triggers);
                    }
                    TriggerScope::Profile => {
                        p.adaptive_triggers = triggers;
                        self.apply(p)?;
                    }
                }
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
                }
                RadialAction::ToggleHidePhysical => {
                    self.send(Update::Hide(!self.hide))?;
                    self.hide = !self.hide;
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
        );
        hub.profile.wired_mode = OutputMode::Keyboard;
        hub.follow_focus(&[]).unwrap();
        assert_eq!(hub.state().effective_mode, OutputMode::Xbox360);
        hub.foreground = Box::new(NoForeground);
        hub.follow_focus(&[]).unwrap();
        assert_eq!(hub.state().effective_mode, OutputMode::Keyboard);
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
        );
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
