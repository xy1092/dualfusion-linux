//! One reader/mapper/writer owns all device handles. Neither subscriber
//! backpressure nor IPC serialization reaches this thread.
use crate::{
    devices::{Devices, Diagnostics},
    linux::{hidraw::Identity, rt},
    mock::{Injection, Mock},
};
use crossbeam_queue::ArrayQueue;
use dualfusion_core::{
    FusionEngine, OutputMode, Profile, RawFrame, Transport,
    gyro::GyroMode,
    profiles::AdaptiveTriggerProfile,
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
    Mode(Transport, OutputMode),
    Pause(bool),
    Hide(bool),
    Mute(bool),
    Profile(Box<Profile>),
    Radial(RadialTrigger, ScreenAnchor, SliderTarget),
    Global(AdaptiveTriggerProfile),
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
pub struct Sample {
    pub id: Option<Identity>,
    pub time: u64,
    pub raw: RawFrame,
    pub wheel: Option<Wheel>,
    pub actions: RadialChanges,
    pub tap: bool,
    pub log: Option<OpsFrame>,
    pub diag: Diagnostics,
}

pub struct Bus {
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
    reset_motors: bool,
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
            reset_motors: false,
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

    fn publish_wheel(&self, bus: &Bus, now: u64) {
        bus.frames.force_push(Sample {
            id: self.device.as_ref().map(|d| d.physical.id),
            time: now,
            raw: self.last,
            wheel: Some(self.wheel()),
            actions: RadialChanges::default(),
            tap: false,
            log: None,
            diag: self.diag,
        });
    }

    fn command(&mut self, bus: &Bus, change: Update, now: u64) {
        match change {
            Update::Mode(t, mode) => {
                self.engine.set_mode(t, mode);
            }
            Update::Mute(v) => self.engine.set_muted(v),
            Update::Pause(v) => {
                self.paused = v;
                self.engine.set_paused(v);
                if v {
                    self.test = None;
                    self.reset_motors = true;
                }
            }
            Update::Hide(v) => self.engine.hide_physical = v,
            Update::Profile(p) => self.engine.set_profile(*p),
            Update::Radial(trigger, anchor, target) => {
                self.engine.set_radial_controls(trigger, anchor, target);
                if self.mock.is_none()
                    && self.device.is_none()
                    && self.engine.radial_snapshot().open
                {
                    self.publish_wheel(bus, now);
                }
            }
            Update::Global(p) => self.engine.global_triggers = Some(p),
            Update::Inject(Injection::Radial(open)) => {
                if open {
                    self.engine.open_radial(&self.last, now);
                } else {
                    self.engine.close_radial();
                }
                self.publish_wheel(bus, now);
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
        self.engine.ops.subscribed = bus.log_clients.load(Ordering::Relaxed) != 0;
        if self.mock.is_none() {
            self.engine
                .set_muted(bus.audio.muted.load(Ordering::Acquire));
            bus.audio
                .rumble
                .store(self.engine.profile().rumble_percent, Ordering::Relaxed);
        }
        let step = self.engine.process_frame(raw, now, id.transport);
        if self.mock.is_none() {
            bus.audio.paused.store(step.paused, Ordering::Release);
            if step.mute_toggled {
                bus.audio.set_mute(step.state.0[8] != 0, false);
            }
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
        if step.paused && !self.paused {
            self.test = None;
            self.reset_motors = true;
        }
        self.paused = step.paused;
        let mut state = step.state;
        self.diag.haptic_peak = 0;
        self.diag.audio_peak = 0;
        if let Some((kind, until)) = self.test {
            if now < until {
                match kind {
                    None => self.diag.audio_peak = 80,
                    Some(TestKind::Triggers) => {}
                    Some(_) => self.diag.haptic_peak = 80,
                }
                test_output(kind, &mut state);
            } else {
                self.test = None;
                if kind == Some(TestKind::Triggers) && state.0[0] & 0x0c == 0 {
                    state
                        .left_trigger(AdaptiveTriggerEffect::Off)
                        .right_trigger(AdaptiveTriggerEffect::Off);
                }
                self.reset_motors = true;
            }
        }
        if self.reset_motors {
            state.rumble(0, 0);
            if self.paused {
                state
                    .left_trigger(AdaptiveTriggerEffect::Off)
                    .right_trigger(AdaptiveTriggerEffect::Off);
            }
            self.reset_motors = false;
        }
        if let Some(dev) = &mut self.device {
            dev.deliver(&step.mapped, state, &mut self.diag);
        } else if id.transport == Transport::Bluetooth && raw.sequence.is_multiple_of(4) {
            self.diag.packets[0] += 1;
        }
        bus.frames.force_push(Sample {
            id: Some(id),
            time: now,
            raw,
            wheel: Some(wheel),
            actions,
            tap,
            log: self.engine.ops.pop(),
            diag: self.diag,
        });
    }
    fn disconnected(&self, bus: &Bus) {
        let wheel = self.wheel();
        bus.frames.force_push(Sample {
            id: None,
            time: 0,
            raw: RawFrame::default(),
            wheel: wheel.open.then_some(wheel),
            actions: RadialChanges::default(),
            tap: false,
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
        let pointer = p.touchpad.mode != TouchpadMode::Native
            || matches!(p.gyro.mode, GyroMode::Mouse | GyroMode::FlickStick);
        dev.configure(
            p.mode(id.transport),
            input.engine.hide_physical,
            pointer,
            &mut input.diag,
        );
        dev.feedback(p.rumble_percent, input.paused, now / 1000, &mut input.diag);
        match dev.read() {
            Ok(Some(raw)) => input.frame(&bus, id, raw, start.elapsed().as_micros() as u64),
            Ok(None) => {}
            Err(e) => {
                eprintln!("controller disconnected: {e}");
                input.device = None;
                // A replacement pad on the same transport must not inherit a
                // held chord, mute timer, touch glide or pending motor test.
                let mut engine = FusionEngine::new(input.engine.profile().clone());
                engine.set_muted(input.engine.muted());
                engine.set_paused(input.paused);
                engine.hide_physical = input.engine.hide_physical;
                engine.global_triggers = input.engine.global_triggers;
                input.engine = engine;
                input.test = None;
                input.diag = Diagnostics::default();
                input.disconnected(&bus);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
