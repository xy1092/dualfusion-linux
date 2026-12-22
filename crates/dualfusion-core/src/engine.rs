use crate::{
    OutputMode, Profile, RawFrame, Transport,
    axes::{Stick, TriggerState, normalize, to_bytes},
    gyro::{Activation, GyroMode, GyroState},
    mapping::{
        ButtonMapper, KeyboardMapper, KeyboardMouseDelta, SwipeAction, TOUCH_LEFT, TOUCH_RIGHT,
    },
    profiles::{AdaptiveTriggerProfile, GuideMethod, LiveParams},
    radial::{
        MuteEvent, MuteTapDetector, PsChordGuard, RadialChanges, RadialSession, RadialTrigger,
    },
    seconds,
    telemetry::{LatencyHistogram, OpsFrame, OpsLog},
    touchpad::{Swipe, Touchpad, TouchpadMode},
};
use dualfusion_ipc::{RadialStateSnapshot, ScreenAnchor, SliderTarget};
use dualfusion_proto::{MicLed, OutputState47, buttons::*};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Xbox360Output {
    /// XInput button layout, positive stick Y is up.
    pub buttons: u16,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
    pub lt: u8,
    pub rt: u8,
}

impl Xbox360Output {
    fn from_frame(frame: &RawFrame, [left, right]: [Stick; 2]) -> Self {
        let mut buttons = 0;
        for (source, dest) in [
            (UP, 1),
            (DOWN, 2),
            (LEFT, 4),
            (RIGHT, 8),
            (OPTIONS, 0x10),
            (CREATE, 0x20),
            (L3, 0x40),
            (R3, 0x80),
            (L1, 0x100),
            (R1, 0x200),
            (PS, 0x400),
            (CROSS, 0x1000),
            (CIRCLE, 0x2000),
            (SQUARE, 0x4000),
            (TRIANGLE, 0x8000),
        ] {
            if frame.buttons & source != 0 {
                buttons |= dest;
            }
        }
        let axis = |v: f32| (v * if v < 0.0 { 32768.0 } else { 32767.0 }).round() as i16;
        Self {
            buttons,
            lx: axis(left[0]),
            ly: axis(-left[1]),
            rx: axis(right[0]),
            ry: axis(-right[1]),
            lt: frame.l2,
            rt: frame.r2,
        }
    }
}

/// Logical controls for the backend, not a packed HID buffer. Buttons retain
/// proto bit positions; DS4 touch Y is scaled to 0..942.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ds4Output {
    pub frame: RawFrame,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualDs5Output {
    pub frame: RawFrame,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamepadOutput {
    Xbox360(Xbox360Output),
    Ds4(Ds4Output),
    VirtualDs5(VirtualDs5Output),
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct MappedOutput {
    pub gamepad: Option<GamepadOutput>,
    /// Touchpad/gyro pointer movement can accompany a virtual gamepad.
    pub keyboard: KeyboardMouseDelta,
}

#[derive(Debug)]
pub struct EngineStepOutput<'a> {
    pub mode: OutputMode,
    pub mapped: MappedOutput,
    pub radial: &'a RadialStateSnapshot,
    pub changes: RadialChanges,
    pub mute_toggled: bool,
    pub paused: bool,
    pub state: OutputState47,
}

/// All transient input state must be discarded together on a profile/mode
/// change or menu capture. No heap-owned profile data lives here.
#[derive(Default)]
struct Pipeline {
    buttons: ButtonMapper,
    keyboard: KeyboardMapper,
    triggers: [TriggerState; 2],
    touch: Touchpad,
    swipe: Swipe,
    gyro: GyroState,
}

impl Pipeline {
    fn map(
        &mut self,
        p: &Profile,
        mode: OutputMode,
        mut frame: RawFrame,
        now: u64,
        dt: f32,
        tap: bool,
    ) -> MappedOutput {
        let mut sticks = [normalize(frame.lx, frame.ly), normalize(frame.rx, frame.ry)];
        if p.swap_sticks {
            sticks.swap(0, 1);
        }
        sticks[0] = p.left_stick.apply(sticks[0]);
        sticks[1] = p.right_stick.apply(sticks[1]);
        frame.l2 = self.triggers[0].apply(p.l2_trigger, frame.l2);
        frame.r2 = self.triggers[1].apply(p.r2_trigger, frame.r2);
        for (button, value) in [(L2, frame.l2), (R2, frame.r2)] {
            if value > 0 {
                frame.buttons |= button;
            } else {
                frame.buttons &= !button;
            }
        }
        let motion = self.gyro.update(&p.gyro, &frame, sticks[1], tap, now, dt);
        if p.gyro.mode == GyroMode::FlickStick {
            sticks[1] = [0.0; 2];
        }
        for (axis, change) in sticks[1].iter_mut().zip(motion.stick) {
            *axis = (*axis + change).clamp(-1.0, 1.0);
        }
        [frame.lx, frame.ly] = to_bytes(sticks[0]);
        [frame.rx, frame.ry] = to_bytes(sticks[1]);
        let click = frame.buttons & TOUCH_CLICK != 0;
        let split_bound = p.touchpad.touch_split_click
            && (p.binds_in(TOUCH_LEFT, mode) || p.binds_in(TOUCH_RIGHT, mode));
        let bound = p.binds_in(TOUCH_CLICK, mode) || split_bound;
        let mut keyboard = self
            .touch
            .update(&p.touchpad, frame.touch, click && !bound, now);
        if bound && click {
            // A mapped physical click must not double as a mouse tap.
            self.touch.cancel_tap();
        }
        if mode == OutputMode::Direct {
            keyboard = KeyboardMouseDelta {
                gesture: keyboard.gesture,
                ..Default::default()
            };
        } else {
            keyboard.dx += motion.mouse[0];
            keyboard.dy += motion.mouse[1];
        }
        let swipe = self
            .swipe
            .update(&p.touchpad, frame.touch, click, keyboard.gesture, now);
        if click && split_bound {
            frame.buttons &= !TOUCH_CLICK;
            for point in frame.touch.iter().filter(|p| p.active) {
                frame.buttons |= if point.x < 960 {
                    TOUCH_LEFT
                } else {
                    TOUCH_RIGHT
                };
            }
        }
        if p.touchpad.mode != TouchpadMode::Native {
            frame.touch = Default::default();
            if !bound {
                frame.buttons &= !TOUCH_CLICK;
            }
        }
        (frame.buttons, [frame.l2, frame.r2]) = self.buttons.map(
            &p.button_map,
            &p.chords,
            frame.buttons,
            [frame.l2, frame.r2],
            now,
            &mut keyboard,
        );
        match swipe {
            SwipeAction::Button(mask) => {
                frame.buttons |= mask;
                if mask & L2 != 0 {
                    frame.l2 = 255;
                }
                if mask & R2 != 0 {
                    frame.r2 = 255;
                }
            }
            SwipeAction::Key(action) => keyboard.action(action),
            SwipeAction::None => {}
        }
        if p.guide_method == GuideMethod::Disabled {
            frame.buttons &= !PS;
        }
        if mode != OutputMode::Keyboard {
            frame.buttons &= !(TOUCH_LEFT | TOUCH_RIGHT);
        }
        let gamepad = match mode {
            OutputMode::Xbox360 => Some(GamepadOutput::Xbox360(Xbox360Output::from_frame(
                &frame, sticks,
            ))),
            OutputMode::Ds4 => {
                frame.buttons &= 0x3ffff;
                for point in &mut frame.touch {
                    point.y = ((u32::from(point.y.min(1079)) * 942 + 539) / 1079) as u16;
                }
                Some(GamepadOutput::Ds4(Ds4Output { frame }))
            }
            OutputMode::VirtualDs5 => Some(GamepadOutput::VirtualDs5(VirtualDs5Output { frame })),
            OutputMode::Keyboard => {
                self.keyboard
                    .apply(&p.keyboard_preset, frame.buttons, sticks, dt, &mut keyboard);
                None
            }
            OutputMode::Direct => None,
        };
        MappedOutput { gamepad, keyboard }
    }
}

fn neutral(mode: OutputMode) -> MappedOutput {
    let frame = RawFrame {
        lx: 128,
        ly: 128,
        rx: 128,
        ry: 128,
        ..RawFrame::default()
    };
    let gamepad = match mode {
        OutputMode::Xbox360 => Some(GamepadOutput::Xbox360(Xbox360Output::default())),
        OutputMode::Ds4 => Some(GamepadOutput::Ds4(Ds4Output { frame })),
        OutputMode::VirtualDs5 => Some(GamepadOutput::VirtualDs5(VirtualDs5Output { frame })),
        _ => None,
    };
    MappedOutput {
        gamepad,
        keyboard: KeyboardMouseDelta::default(),
    }
}

pub struct FusionEngine {
    profile: Profile,
    pipeline: Pipeline,
    transport: Option<Transport>,
    last_us: Option<u64>,
    paused: bool,
    muted: bool,
    system_volume: u8,
    guard: PsChordGuard,
    mute: MuteTapDetector,
    radial: RadialSession,
    captured_triggers: [bool; 2],
    pub hide_physical: bool,
    pub global_triggers: Option<AdaptiveTriggerProfile>,
    pub latency: LatencyHistogram,
    pub ops: OpsLog,
}

impl FusionEngine {
    pub fn new(profile: Profile) -> Self {
        Self {
            profile,
            pipeline: Pipeline::default(),
            transport: None,
            last_us: None,
            paused: false,
            muted: false,
            system_volume: 80,
            guard: PsChordGuard::default(),
            mute: MuteTapDetector::default(),
            radial: RadialSession::default(),
            captured_triggers: [false; 2],
            hide_physical: false,
            global_triggers: None,
            latency: LatencyHistogram::default(),
            ops: OpsLog::default(),
        }
    }
    pub fn profile(&self) -> &Profile {
        &self.profile
    }
    pub fn muted(&self) -> bool {
        self.muted
    }
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }
    pub fn set_live_params(&mut self, params: LiveParams) {
        self.profile.set_live_params(params);
        self.radial.set_slider_value(self.slider_value());
    }
    pub fn set_system_volume(&mut self, volume: u8) {
        if self.system_volume != volume {
            self.system_volume = volume;
            if self.profile.speaker_volume < 0
                && self.profile.slider_target == SliderTarget::SpeakerVol
            {
                self.radial.set_slider_value(volume.into());
            }
        }
    }
    pub fn set_profile(&mut self, profile: Profile) {
        self.profile = profile;
        self.radial.close();
        self.pipeline = Pipeline::default();
        self.last_us = None;
    }
    pub fn set_mode(&mut self, transport: Transport, mode: OutputMode) {
        self.profile.set_mode(transport, mode);
        self.pipeline = Pipeline::default();
    }
    pub fn set_paused(&mut self, paused: bool) {
        if paused != self.paused {
            self.mute = MuteTapDetector::default();
            self.pipeline = Pipeline::default();
        }
        self.paused = paused;
    }

    fn slider_value(&self) -> f32 {
        let p = &self.profile;
        match p.slider_target {
            SliderTarget::Rumble => f32::from(p.rumble_percent),
            SliderTarget::SpeakerVol => {
                f32::from(u8::try_from(p.speaker_volume).unwrap_or(self.system_volume))
            }
            SliderTarget::A2hGain => p.audio_to_haptics.gain,
        }
    }

    pub fn set_radial_controls(
        &mut self,
        trigger: RadialTrigger,
        anchor: ScreenAnchor,
        target: SliderTarget,
    ) {
        self.profile.radial_trigger = trigger;
        self.profile.anchor = anchor;
        self.profile.slider_target = target;
        self.radial
            .set_controls(anchor, target, self.slider_value());
    }

    pub fn open_radial(&mut self, frame: &RawFrame, now: u64) {
        let p = &self.profile;
        self.radial
            .open(frame, now, p.anchor, p.slider_target, self.slider_value());
        self.pipeline = Pipeline::default();
        self.capture(frame);
    }

    pub fn close_radial(&mut self) {
        self.radial.close();
    }

    pub fn radial_snapshot(&self) -> &RadialStateSnapshot {
        self.radial.snapshot()
    }

    fn capture(&mut self, raw: &RawFrame) {
        self.guard.suppress_until_release(raw.buttons);
        self.captured_triggers = [raw.l2 > 0, raw.r2 > 0];
    }

    fn apply_changes(&mut self, changes: RadialChanges, transport: Transport) {
        if let Some(mode) = changes.confirm {
            self.set_mode(transport, mode);
        }
        if changes.toggle_pause {
            self.set_paused(!self.paused);
        }
        self.hide_physical ^= changes.toggle_hide;
        if let Some((target, value)) = changes.slider {
            match target {
                SliderTarget::Rumble => self.profile.rumble_percent = value.round() as u8,
                SliderTarget::SpeakerVol => self.profile.speaker_volume = value.round() as i8,
                SliderTarget::A2hGain => self.profile.audio_to_haptics.gain = value,
            }
        }
    }

    pub fn process_frame(
        &mut self,
        raw: RawFrame,
        now_us: u64,
        transport: Transport,
    ) -> EngineStepOutput<'_> {
        if self.transport != Some(transport) {
            if self.transport.is_some() {
                self.guard = PsChordGuard::default();
                self.mute = MuteTapDetector::default();
                self.captured_triggers = [false; 2];
                self.radial.close();
            }
            self.transport = Some(transport);
            self.last_us = None;
            self.pipeline = Pipeline::default();
            self.latency = LatencyHistogram::default();
        }
        self.latency.record(now_us);
        let dt = seconds(
            self.last_us
                .replace(now_us)
                .map_or(0, |prev| now_us.saturating_sub(prev)),
        )
        .min(0.1);
        let trigger = self.profile.radial_trigger;
        let guarded = self.guard.filter(raw.buttons, trigger, now_us);
        let was_open = self.radial.snapshot().open;
        // Drop mute edges initiated while the wheel owns the input, including
        // a release arriving after the closing frame.
        let mode_before = self.profile.mode(transport);
        let bound_mute = self.profile.binds_in(MUTE, mode_before);
        let gyro_mute = self.profile.gyro.mode != GyroMode::Off
            && self.profile.gyro.activation == Activation::ToggleMute;
        let mute = if self.paused || was_open {
            self.mute = MuteTapDetector::default();
            MuteEvent::None
        } else {
            self.mute
                .update(guarded.buttons & MUTE != 0, trigger, now_us)
        };
        if !was_open && (guarded.open || mute == MuteEvent::Open) {
            self.open_radial(&raw, now_us);
        }
        let captured = self.radial.snapshot().open;
        let tap = !captured && mute == MuteEvent::Tap;
        let mute_toggled = tap && !gyro_mute && !bound_mute;
        if mute_toggled {
            self.muted = !self.muted;
        }
        let changes = if captured {
            self.capture(&raw);
            let actions = self.radial.update(&raw, now_us);
            self.apply_changes(actions, transport);
            actions
        } else {
            RadialChanges::default()
        };
        let mode = self.profile.mode(transport);
        let bound_mute_now = self.profile.binds_in(MUTE, mode);
        let mut frame = raw;
        frame.buttons = guarded.buttons;
        if trigger == RadialTrigger::MuteHold || !bound_mute_now {
            frame.buttons &= !MUTE;
        }
        for (blocked, axis) in self
            .captured_triggers
            .iter_mut()
            .zip([&mut frame.l2, &mut frame.r2])
        {
            *blocked &= *axis > 0;
            if *blocked {
                *axis = 0;
            }
        }
        let mapped = if captured
            || self.paused
            || (mode == OutputMode::Direct && !self.profile.has_shortcuts())
        {
            neutral(mode)
        } else {
            self.pipeline
                .map(&self.profile, mode, frame, now_us, dt, tap)
        };
        let mut state = OutputState47::default();
        state.mic_led(if self.muted {
            MicLed::Solid
        } else {
            MicLed::Off
        });
        if mode != OutputMode::Direct && !self.paused {
            let [left, right] = self
                .profile
                .adaptive_triggers
                .effects(self.global_triggers.as_ref());
            state
                .left_trigger(left)
                .right_trigger(right)
                .lightbar(self.profile.lightbar_mode.rgb(raw.battery.percent));
        }
        self.ops.record(
            OpsFrame {
                timestamp_us: now_us,
                raw_input: raw,
                mapped_output: mapped,
            },
            mode,
            self.paused,
        );
        EngineStepOutput {
            mode,
            mapped,
            radial: self.radial.snapshot(),
            changes,
            mute_toggled,
            paused: self.paused,
            state,
        }
    }
}
