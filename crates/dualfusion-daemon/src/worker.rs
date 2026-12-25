//! One reader/mapper/writer owns all device handles. Neither subscriber
//! backpressure nor IPC serialization reaches this thread.
use crate::{
    devices::{Devices, Diagnostics, EndpointTarget, LocalOutput},
    linux::{
        hidraw::{Device, Identity},
        rt,
    },
    mock::{Injection, Mock},
};
use crossbeam_queue::ArrayQueue;
use dualfusion_core::{
    FusionEngine, OutputMode, Profile, RawFrame, Transport,
    gyro::GyroMode,
    profiles::{AdaptiveTriggerProfile, LightbarMode, LiveParams},
    radial::{RadialChanges, RadialTrigger},
    telemetry::OpsFrame,
    touchpad::TouchpadMode,
};
use dualfusion_ipc::{RadialSector, ScreenAnchor, SliderTarget, TestKind};
use dualfusion_proto::{AdaptiveTriggerEffect, OutputState47};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

pub enum Update {
    LiveParams(LiveParams),
    Pause(bool),
    Hide(bool),
    Mute(bool),
    Profile(Box<Profile>),
    Radial(RadialTrigger, ScreenAnchor, SliderTarget),
    Global(Option<AdaptiveTriggerProfile>),
    Inject(Injection),
    Test(Option<TestKind>, u32),
}

#[derive(Clone, Copy)]
pub struct Wheel {
    pub open: bool,
    pub sector: RadialSector,
    pub angle: f32,
    pub magnitude: f32,
    pub target: SliderTarget,
    pub value: f32,
}

#[derive(Clone, Copy)]
pub enum SampleTime {
    Frame(u64),
    Status,
    Stale,
}

#[derive(Clone, Copy)]
pub struct Sample {
    pub id: Option<Identity>,
    pub time: SampleTime,
    pub raw: RawFrame,
    pub wheel: Option<Wheel>,
    pub epoch: u64,
    pub log: Option<OpsFrame>,
    pub diag: Diagnostics,
}

// Control actions must not be overwritten by the telemetry ring.
pub struct Action {
    pub epoch: u64,
    pub transport: Transport,
    pub changes: RadialChanges,
    pub tap: bool,
    pub sector: RadialSector,
}

pub struct Bus {
    pub actions: ArrayQueue<Action>,
    pub audio: Arc<crate::audio::Audio>,
    pub commands: ArrayQueue<Update>,
    pub frames: ArrayQueue<Sample>,
    pub stop: AtomicBool,
    pub log_clients: AtomicUsize,
}
impl Default for Bus {
    fn default() -> Self {
        Self {
            audio: Arc::default(),
            commands: ArrayQueue::new(128),
            frames: ArrayQueue::new(2048),
            actions: ArrayQueue::new(2048),
            stop: AtomicBool::new(false),
            log_clients: AtomicUsize::new(0),
        }
    }
}

struct Input {
    engine: FusionEngine,
    mock: Option<Mock>,
    device: Option<Devices>,
    last: RawFrame,
    diag: Diagnostics,
    paused: bool,
    test: Option<(Option<TestKind>, u64)>,
    epoch: u64,
    last_valid_frame_us: u64,
    neutral_pending: bool,
    pause_reset: bool,
}

impl Input {
    fn new(profile: Profile, mock: bool) -> Self {
        Self {
            engine: FusionEngine::new(profile),
            mock: mock.then(Mock::default),
            device: None,
            last: RawFrame {
                lx: 128,
                ly: 128,
                rx: 128,
                ry: 128,
                ..Default::default()
            },
            diag: Diagnostics::default(),
            paused: false,
            test: None,
            epoch: 0,
            last_valid_frame_us: 0,
            neutral_pending: false,
            pause_reset: false,
        }
    }
    fn wheel(&self) -> Wheel {
        let r = self.engine.radial_snapshot();
        Wheel {
            open: r.open,
            sector: r.highlighted_sector,
            angle: r.right_stick_angle_deg,
            magnitude: r.right_stick_magnitude,
            target: r.slider_target,
            value: r.slider_value,
        }
    }

    fn publish_wheel(&self, bus: &Bus, time: SampleTime) {
        bus.frames.force_push(Sample {
            id: self.device.as_ref().map(|d| d.physical.id),
            time,
            raw: self.last,
            wheel: Some(self.wheel()),
            epoch: self.epoch,
            log: None,
            diag: self.diag,
        });
    }

    fn command(&mut self, bus: &Bus, change: Update, now: u64) {
        if matches!(change, Update::Profile(_) | Update::Hide(_))
            && let Some(dev) = &mut self.device
        {
            dev.retry_failed();
        }
        match change {
            Update::LiveParams(params) => self.engine.set_live_params(params),
            Update::Mute(v) => self.engine.set_muted(v),
            Update::Pause(v) => {
                self.paused = v;
                self.engine.set_paused(v);
                if v {
                    self.test = None;
                    self.pause_reset = true;
                    bus.audio.paused.store(true, Ordering::Release);
                }
            }
            Update::Hide(v) => self.engine.hide_physical = v,
            Update::Profile(p) => {
                self.epoch += 1;
                self.engine.set_profile(*p);
            }
            Update::Radial(trigger, anchor, target) => {
                self.engine.set_radial_controls(trigger, anchor, target);
                if self.mock.is_none()
                    && self.device.is_none()
                    && self.engine.radial_snapshot().open
                {
                    self.publish_wheel(bus, SampleTime::Status);
                }
            }
            Update::Global(p) => self.engine.global_triggers = p,
            Update::Inject(Injection::Radial(open)) => {
                if open {
                    self.engine.open_radial(&self.last, now);
                } else {
                    self.engine.close_radial();
                }
                self.publish_wheel(bus, SampleTime::Status);
            }
            Update::Inject(Injection::Packet(i)) => self.diag.packets[usize::from(i)] += 1,
            Update::Inject(event) => {
                if let Some(mock) = &mut self.mock {
                    mock.feed(event);
                }
            }
            Update::Test(kind, duration) => {
                self.test = Some((kind, now + u64::from(duration) * 1000))
            }
        }
    }

    fn frame(&mut self, bus: &Bus, id: Identity, raw: RawFrame, now: u64) {
        self.last = raw;
        self.last_valid_frame_us = now;
        self.neutral_pending = true;
        self.engine.ops.subscribed = bus.log_clients.load(Ordering::Relaxed) != 0;
        if self.mock.is_none() {
            self.engine
                .set_muted(bus.audio.muted.load(Ordering::Acquire));
        }
        self.engine
            .set_system_volume(bus.audio.volume.load(Ordering::Acquire));
        let step = self.engine.process_frame(raw, now, id.transport);
        if self.mock.is_none() && step.mute_toggled {
            bus.audio.set_mute(step.state.0[8] != 0, false);
        }
        let r = step.radial;
        let wheel = Wheel {
            open: r.open,
            sector: r.highlighted_sector,
            angle: r.right_stick_angle_deg,
            magnitude: r.right_stick_magnitude,
            target: r.slider_target,
            value: r.slider_value,
        };
        let actions = step.changes;
        let tap = step.mute_toggled;
        if tap || actions != RadialChanges::default() {
            bus.actions.force_push(Action {
                epoch: self.epoch,
                transport: id.transport,
                changes: actions,
                tap,
                sector: wheel.sector,
            });
        }
        self.paused = step.paused;
        self.pause_reset = false;
        if let Some(dev) = &mut self.device {
            dev.deliver(&step.mapped, &mut self.diag);
        } else if id.transport == Transport::Bluetooth && raw.sequence.is_multiple_of(4) {
            self.diag.packets[0] += 1;
        }
        let state = step.state;
        self.reconcile(bus, id.transport, now, Some(state));
        bus.frames.force_push(Sample {
            id: Some(id),
            time: SampleTime::Frame(now),
            raw,
            wheel: Some(wheel),
            epoch: self.epoch,
            log: self.engine.ops.pop(),
            diag: self.diag,
        });
    }
    fn safety_frame(&mut self, bus: &Bus, now: u64) -> Option<RawFrame> {
        let stale = self.neutral_pending && now.saturating_sub(self.last_valid_frame_us) >= 250_000;
        if !self.pause_reset && !stale {
            return None;
        }
        self.pause_reset = false;
        // Do not feed a synthetic release to the mapper (mute taps, chords,
        // wheel actions), nor count it as a valid polling sample.
        self.engine.set_paused(true);
        self.engine.set_paused(self.paused);
        let neutral = RawFrame {
            lx: 128,
            ly: 128,
            rx: 128,
            ry: 128,
            battery: self.last.battery,
            sequence: self.last.sequence.wrapping_add(1),
            ..Default::default()
        };
        if stale {
            self.neutral_pending = false;
            self.last = neutral;
            self.publish_wheel(bus, SampleTime::Stale);
        }
        Some(neutral)
    }

    fn idle(&mut self, bus: &Bus, transport: Transport, now: u64) {
        if let Some(neutral) = self.safety_frame(bus, now)
            && let Some(dev) = &mut self.device
            && dev.neutral(&neutral).is_err()
        {
            self.diag.write_errors += 1;
            self.pause_reset = true;
        }
        self.reconcile(bus, transport, now, None);
    }

    // Deadlines and policy changes run on every poll, not just gamepad frames.
    fn reconcile(
        &mut self,
        bus: &Bus,
        transport: Transport,
        now: u64,
        state: Option<OutputState47>,
    ) {
        let p = self.engine.profile();
        let mode = self
            .diag
            .effective_mode
            .unwrap_or_else(|| p.mode(transport));
        let override_triggers = p.override_native_triggers || self.engine.global_triggers.is_some();
        let mut local = LocalOutput {
            paused: self.paused,
            percent: p.rumble_percent,
            manual_triggers: override_triggers
                || !(matches!(mode, OutputMode::Direct | OutputMode::VirtualDs5)
                    || (mode == OutputMode::Xbox360 && p.xbox_impulse_triggers)),
            ..Default::default()
        };
        bus.audio.paused.store(self.paused, Ordering::Release);
        bus.audio.rumble.store(local.percent, Ordering::Relaxed);
        if !self.paused {
            let battery = self.last.battery.percent;
            let rgb = p.lightbar_mode != LightbarMode::Off
                && !(p.lightbar_mode == LightbarMode::BatteryGradient && battery == 0);
            if mode != OutputMode::Direct
                && let Some(state) = state
            {
                local.state = state;
            } else {
                // Direct owns only requested effects. Also refresh on idle polls.
                let [left, right] = p
                    .adaptive_triggers
                    .effects(self.engine.global_triggers.as_ref());
                if mode != OutputMode::Direct
                    || override_triggers
                    || [left, right] != [AdaptiveTriggerEffect::Off; 2]
                {
                    local.state.left_trigger(left).right_trigger(right);
                    if mode == OutputMode::Direct {
                        local.manual_triggers = true;
                    }
                }
                if rgb {
                    local.state.lightbar(p.lightbar_mode.rgb(battery));
                }
            }
            if !rgb && mode != OutputMode::Direct {
                local.state.release_lightbar();
            }
        }
        local
            .state
            .mic_led(if bus.audio.muted.load(Ordering::Acquire) {
                dualfusion_proto::MicLed::Solid
            } else {
                dualfusion_proto::MicLed::Off
            });
        self.diag.haptic_peak = 0;
        self.diag.audio_peak = 0;
        if let Some((kind, until)) = self.test {
            if self.paused || now >= until {
                self.test = None;
            } else {
                match kind {
                    None => self.diag.audio_peak = 80,
                    Some(TestKind::Triggers) => {}
                    Some(_) => self.diag.haptic_peak = 80,
                }
                test_output(kind, &mut local.test);
            }
        }
        if let Some(dev) = &mut self.device {
            dev.reconcile(local, &mut self.diag);
        }
    }

    fn preempt(&mut self, usb: Device, no_acl: bool, bus: &Bus) {
        // The scan may have raced a disconnect or a subsequent USB attach.
        if usb.id.transport == Transport::Usb
            && self
                .device
                .as_ref()
                .is_some_and(|d| d.physical.id.transport == Transport::Bluetooth)
        {
            self.detach();
            self.device = Some(Devices::attach(usb, no_acl, &mut self.diag, &bus.audio));
        }
    }

    fn detach(&mut self) {
        self.device = None;
        let mut engine = FusionEngine::new(self.engine.profile().clone());
        engine.set_muted(self.engine.muted());
        engine.set_paused(self.paused);
        engine.hide_physical = self.engine.hide_physical;
        engine.global_triggers = self.engine.global_triggers;
        self.engine = engine;
        self.test = None;
        self.last = RawFrame {
            lx: 128,
            ly: 128,
            rx: 128,
            ry: 128,
            ..Default::default()
        };
        self.neutral_pending = false;
        self.diag = Diagnostics::default();
    }

    fn disconnected(&self, bus: &Bus) {
        let wheel = self.wheel();
        bus.frames.force_push(Sample {
            id: None,
            time: SampleTime::Status,
            raw: RawFrame::default(),
            wheel: wheel.open.then_some(wheel),
            epoch: self.epoch,
            log: None,
            diag: self.diag,
        });
    }
}
fn test_output(kind: Option<TestKind>, state: &mut OutputState47) {
    match kind {
        Some(TestKind::Triggers) => {
            let pulse = AdaptiveTriggerEffect::Feedback {
                start_pos: 3,
                force: 6,
            };
            state.left_trigger(pulse).right_trigger(pulse);
        }
        Some(TestKind::HapticsLeft) => {
            state.rumble(0, 200);
        }
        Some(TestKind::HapticsRight) => {
            state.rumble(200, 0);
        }
        Some(TestKind::HapticsBoth) => {
            state.rumble(200, 200);
        }
        None => {}
    }
}

pub fn run(bus: Arc<Bus>, profile: Profile, mock: bool, no_acl: bool) {
    let mut input = Input::new(profile, mock);
    let start = Instant::now();
    let mut scan = start;
    let mut tick = start;
    // Discovery uses sysfs and allocates. Keep it off the promoted HID loop
    // and only preempt after opening and verifying a usable USB descriptor.
    let usb = Arc::new(ArrayQueue::new(1));
    let probe = (!mock).then(|| {
        let bus = bus.clone();
        let usb = usb.clone();
        thread::spawn(move || {
            while !bus.stop.load(Ordering::Acquire) {
                thread::park_timeout(Duration::from_secs(1));
                if bus.audio.transport.load(Ordering::Acquire) == crate::audio::BT
                    && usb.is_empty()
                    && let Some(device) = Device::probe_usb(&bus.audio)
                {
                    let _ = usb.push(device);
                }
            }
        })
    });
    if !mock {
        rt::promote();
    }
    while !bus.stop.load(Ordering::Acquire) {
        let now = start.elapsed().as_micros() as u64;
        if let Some(change) = bus.commands.pop() {
            input.command(&bus, change, input.mock.as_ref().map_or(now, |m| m.clock));
        }
        if let Some(m) = input.mock.as_mut() {
            let raw = m.tick();
            let (id, clock, period) = (m.id, m.clock, m.period());
            input.frame(&bus, id, raw, clock);
            tick += Duration::from_micros(period);
            if tick.elapsed() > Duration::from_millis(100) {
                tick = Instant::now();
            }
            thread::sleep(tick.saturating_duration_since(Instant::now()));
            continue;
        }
        if let Some(device) = usb.pop() {
            input.preempt(device, no_acl, &bus);
        }
        if input.device.is_none() {
            if Instant::now() >= scan {
                input.device = Devices::discover(no_acl, &mut input.diag, &bus.audio);
                if input.device.is_none() {
                    input.disconnected(&bus);
                }
                scan = Instant::now() + Duration::from_millis(500);
            }
            if input.device.is_none() {
                thread::sleep(Duration::from_millis(10));
                continue;
            }
        }
        let dev = input.device.as_mut().unwrap();
        let id = dev.physical.id;
        let p = input.engine.profile();
        let pointer = p.has_shortcuts()
            || (p.mode(id.transport) != OutputMode::Direct
                && (p.touchpad.mode != TouchpadMode::Native
                    || matches!(p.gyro.mode, GyroMode::Mouse | GyroMode::FlickStick)));
        let before = input.diag.endpoint_status();
        dev.configure(
            EndpointTarget {
                mode: p.mode(id.transport),
                edge_persona: p.edge_persona,
                xbox_impulse_triggers: p.xbox_impulse_triggers,
                hide: input.engine.hide_physical,
                pointer,
            },
            now,
            &mut input.diag,
        );
        dev.feedback(input.paused, now, p.xbox_impulse_strength, &mut input.diag);
        match dev.read() {
            Ok(Some(raw)) => input.frame(&bus, id, raw, start.elapsed().as_micros() as u64),
            Ok(None) => {
                input.idle(&bus, id.transport, start.elapsed().as_micros() as u64);
                if before != input.diag.endpoint_status() {
                    input.publish_wheel(&bus, SampleTime::Status);
                }
            }
            Err(e) => {
                eprintln!("controller disconnected: {e}");
                input.detach();
                input.disconnected(&bus);
            }
        }
    }
    if let Some(probe) = probe {
        probe.thread().unpark();
        let _ = probe.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verified_usb_preempts_bt_once_without_inheriting_a_test() {
        use std::os::{fd::OwnedFd, unix::net::UnixDatagram};
        let usb = || Device::simulated_usb(OwnedFd::from(UnixDatagram::unbound().unwrap()).into());
        let bus = Bus::default();
        let mut input = Input::new(Profile::default(), false);
        let mut bt = usb();
        bt.id.transport = Transport::Bluetooth;
        input.device = Some(Devices::attach(bt, true, &mut input.diag, &bus.audio));
        input.command(&bus, Update::Test(Some(TestKind::Triggers), 500), 10);
        input.preempt(usb(), true, &bus);
        assert_eq!(
            bus.audio.transport.load(Ordering::Acquire),
            crate::audio::USB
        );
        assert!(input.test.is_none());
        input.command(&bus, Update::Test(Some(TestKind::Triggers), 500), 20);
        input.preempt(usb(), true, &bus);
        assert!(input.test.is_some());
    }

    #[test]
    fn watchdog_publishes_one_neutral_sample_and_restarts_polling_window() {
        use crate::{
            control::Control,
            traits::{NoAudio, NoForeground},
        };
        use dualfusion_ipc::{IpcEvent, Topic};
        use std::os::{fd::OwnedFd, unix::net::UnixDatagram};
        let bus = Arc::<Bus>::default();
        let mut hub = Control::new(
            bus.clone(),
            false,
            Default::default(),
            None,
            Box::new(NoAudio),
            Box::new(NoForeground),
        )
        .unwrap();
        let mut input = Input::new(Profile::default(), false);
        let (tx, _rx) = UnixDatagram::pair().unwrap();
        let device = Device::simulated_usb(OwnedFd::from(tx).into());
        let id = device.id;
        input.device = Some(Devices::attach(device, true, &mut input.diag, &bus.audio));
        let held = RawFrame {
            buttons: 1,
            l2: 200,
            rx: 240,
            ..Default::default()
        };
        let poll = |hub: &mut Control| {
            hub.request(1, serde_json::json!({"op":"poll_info"}))
                .unwrap()["data"]["measured_hz"]
                .as_u64()
                .unwrap()
        };
        input.frame(&bus, id, held, 1000);
        input.frame(&bus, id, held, 2000);
        assert_eq!(poll(&mut hub), 1000);
        input.idle(&bus, id.transport, 251_999);
        assert!(bus.frames.is_empty());
        input.idle(&bus, id.transport, 252_000);
        input.idle(&bus, id.transport, 300_000);
        assert_eq!(bus.frames.len(), 1);
        assert_eq!(poll(&mut hub), 0);
        let Some(IpcEvent::Telemetry(t)) = hub.event(Topic::Telemetry) else {
            panic!()
        };
        assert_eq!((t.buttons, t.l2, t.rx), (0, 0, 128));
        assert!(t.polling_histogram.iter().all(|&x| x == 0));
        input.frame(&bus, id, held, 400_000);
        assert_eq!(poll(&mut hub), 0);
        input.frame(&bus, id, held, 402_000);
        assert_eq!(poll(&mut hub), 500);
    }

    #[test]
    fn direct_releases_unrequested_effects_and_mute_wins_over_frame_state() {
        use std::os::{fd::OwnedFd, unix::net::UnixDatagram};
        let (tx, rx) = UnixDatagram::pair().unwrap();
        rx.set_nonblocking(true).unwrap();
        let receive = || {
            let mut packet = [0; 48];
            assert_eq!(rx.recv(&mut packet).unwrap(), packet.len());
            OutputState47(packet[1..].try_into().unwrap())
        };
        let bus = Bus::default();
        bus.audio.muted.store(true, Ordering::Release);
        let mut profile = Profile {
            wired_mode: OutputMode::Direct,
            lightbar_mode: LightbarMode::Off,
            ..Default::default()
        };
        let mut input = Input::new(profile.clone(), false);
        let usb = Device::simulated_usb(OwnedFd::from(tx).into());
        input.device = Some(Devices::attach(usb, true, &mut input.diag, &bus.audio));
        assert_eq!(receive().0[0], 0xf0);
        let reconcile = |input: &mut Input| {
            input.reconcile(&bus, Transport::Usb, 0, Some(OutputState47::default()));
            receive().0
        };
        let native = reconcile(&mut input);
        assert_eq!((native[0], native[1], native[8]), (0, 1, 1));
        profile.lightbar_mode = LightbarMode::CustomRgb(1, 2, 3);
        profile.adaptive_triggers.sync = false;
        profile.adaptive_triggers.right = AdaptiveTriggerEffect::Raw([7; 11]);
        input.engine.set_profile(profile.clone());
        let manual = reconcile(&mut input);
        assert_eq!((manual[0], manual[10], manual[21]), (12, 7, 5));
        assert_eq!((manual[38], manual[41]), (2, 2));
        assert_eq!(manual[44..], [1, 2, 3]);

        profile.lightbar_mode = LightbarMode::BatteryGradient;
        profile.adaptive_triggers = Default::default();
        input.engine.set_profile(profile);
        let release = reconcile(&mut input);
        assert_eq!((release[1] & 12, release[10]), (8, 5));
        input.engine.global_triggers = Some(Default::default());
        let global = reconcile(&mut input);
        assert_eq!((global[0], global[10], global[21]), (12, 5, 5));
        input.diag.effective_mode = Some(OutputMode::VirtualDs5);
        let virtual_pad = reconcile(&mut input);
        assert_eq!((virtual_pad[1] & 1, virtual_pad[8]), (1, 1));
    }

    #[test]
    fn missing_frames_release_once_and_expire_tests_with_open_fd() {
        use std::os::{fd::OwnedFd, unix::net::UnixDatagram};
        let (tx, rx) = UnixDatagram::pair().unwrap();
        rx.set_nonblocking(true).unwrap();
        let bus = Bus::default();
        let mut input = Input::new(Profile::default(), false);
        let device = Device::simulated_usb(OwnedFd::from(tx).into());
        let id = device.id;
        input.device = Some(Devices::attach(device, true, &mut input.diag, &bus.audio));
        let held = RawFrame {
            buttons: 1,
            l2: 200,
            rx: 240,
            ..Default::default()
        };
        input.frame(&bus, id, held, 1_000);
        let mut packet = [0; 48];
        rx.recv(&mut packet).unwrap();
        assert_eq!(packet[..3], [2, 0xf0, 0xc3]);
        rx.recv(&mut packet).unwrap();
        input.command(&bus, Update::Test(Some(TestKind::Triggers), 10), 2_000);
        let info = allocation_counter::measure(|| {
            input.idle(&bus, id.transport, 2_000);
            rx.recv(&mut packet).unwrap();
            assert_eq!(packet[11], 1);
            input.idle(&bus, id.transport, 12_000);
            rx.recv(&mut packet).unwrap();
            assert_eq!(packet[11], 5);
            assert!(input.test.is_none());
            assert!(input.safety_frame(&bus, 250_999).is_none());
            let release = input.safety_frame(&bus, 251_000).unwrap();
            assert_eq!([release.lx, release.ly, release.rx, release.ry], [128; 4]);
            assert_eq!((release.buttons, release.l2, release.r2), (0, 0, 0));
            assert!(input.safety_frame(&bus, 350_000).is_none());
            input.frame(&bus, id, held, 351_000);
            input.command(
                &bus,
                Update::Test(Some(TestKind::HapticsBoth), 100),
                352_000,
            );
            input.idle(&bus, id.transport, 352_000);
            rx.recv(&mut packet).unwrap();
            assert_eq!(packet[3..5], [200, 200]);
            input.command(&bus, Update::Pause(true), 353_000);
            input.idle(&bus, id.transport, 353_000);
            rx.recv(&mut packet).unwrap();
            assert_eq!(packet[3..5], [0, 0]);
            assert_eq!(packet[1] & 3, 3);
            rx.recv(&mut packet).unwrap();
            assert_eq!(packet[1] & 3, 0);
            assert_eq!(packet[2] & 64, 64);
            assert!(input.safety_frame(&bus, 354_000).is_none());
            assert!(input.test.is_none());
        });
        assert_eq!(info.count_total, 0);
    }

    #[test]
    fn report_processing_and_bounded_queue_overflow_do_not_allocate() {
        let bus = Bus::default();
        bus.log_clients.store(1, Ordering::Relaxed);
        let mut input = Input::new(
            Profile {
                wired_mode: OutputMode::Xbox360,
                ..Profile::default()
            },
            true,
        );
        let id = input.mock.as_ref().unwrap().id;
        let info = allocation_counter::measure(|| {
            for i in 0..=bus.frames.capacity() {
                let f = input.mock.as_mut().unwrap().tick();
                input.frame(&bus, id, f, i as u64 * 1000);
            }
        });
        assert_eq!(info.count_total, 0);
        assert_eq!(bus.frames.len(), bus.frames.capacity());
        assert!(bus.frames.pop().unwrap().log.is_some());
    }

    #[test]
    fn radial_open_and_close_publish_even_when_disconnected() {
        let bus = Bus::default();
        let mut input = Input::new(Profile::default(), false);
        input.command(&bus, Update::Inject(Injection::Radial(true)), 1000);
        let opened = bus.frames.pop().expect("radial open sample");
        assert!(opened.id.is_none());
        assert!(opened.wheel.is_some_and(|w| w.open));

        // Periodic disconnected heartbeat must not clobber an open radial preview.
        input.disconnected(&bus);
        let heartbeat = bus.frames.pop().expect("disconnected heartbeat");
        assert!(heartbeat.wheel.is_some_and(|w| w.open));

        input.command(&bus, Update::Inject(Injection::Radial(false)), 2000);
        let closed = bus.frames.pop().expect("radial close sample");
        assert!(closed.wheel.is_some_and(|w| !w.open));
    }
}
