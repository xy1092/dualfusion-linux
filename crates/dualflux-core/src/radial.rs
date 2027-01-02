//! Report-rate radial controls. Timings and sector centers follow
//! __KEEP_AKIR1N_DUALFLUX_REF__ RadialSession.cs (MIT); times here are microseconds.
use crate::{
    OutputMode, RawFrame,
    axes::{angle_delta, normalize},
    seconds,
};
use dualflux_ipc::{
    BatteryState, RadialAction, RadialSector, RadialStateSnapshot, ScreenAnchor, SliderTarget,
};
use dualflux_proto::buttons::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RadialTrigger {
    #[default]
    MuteHold,
    PsOptions,
    PsCreate,
    TouchOptions,
    L1R1Options,
    Disabled,
}

#[derive(Default)]
pub struct PsChordGuard {
    since: Option<u64>,
    reserved: bool,
    replay_until: u64,
    blocked: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Guarded {
    pub buttons: u32,
    pub open: bool,
}

impl PsChordGuard {
    pub fn suppress_until_release(&mut self, mask: u32) {
        self.blocked |= mask;
        self.since = None;
        self.replay_until = 0;
        self.reserved = false;
    }
    pub fn filter(&mut self, bits: u32, trigger: RadialTrigger, now: u64) -> Guarded {
        self.blocked &= bits;
        let mut buttons = bits & !self.blocked;
        let partner = match trigger {
            RadialTrigger::PsCreate => CREATE,
            RadialTrigger::PsOptions => OPTIONS,
            _ => {
                // Only PS chords reserve or replay a solo press. Other chords
                // consume the complete mask on the first matching report.
                let mask = match trigger {
                    RadialTrigger::TouchOptions => TOUCH_CLICK | OPTIONS,
                    RadialTrigger::L1R1Options => L1 | R1 | OPTIONS,
                    _ => 0,
                };
                let open = mask != 0 && buttons & mask == mask;
                self.suppress_until_release(if open { mask } else { 0 });
                return Guarded {
                    buttons: buttons & !self.blocked,
                    open,
                };
            }
        };
        if buttons & PS != 0 {
            self.replay_until = 0;
            if buttons & partner != 0 {
                self.suppress_until_release(PS | partner);
                return Guarded {
                    buttons: buttons & !(PS | partner),
                    open: true,
                };
            }
            let start = *self.since.get_or_insert(now);
            self.reserved = now.saturating_sub(start) < 90_000;
            if self.reserved {
                buttons &= !PS;
            }
        } else {
            self.since = None;
            if self.reserved {
                self.replay_until = now.saturating_add(20_000);
                self.reserved = false;
            }
            if now < self.replay_until {
                buttons |= PS;
            }
        }
        Guarded {
            buttons,
            open: false,
        }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MuteEvent {
    #[default]
    None,
    Tap,
    Open,
}
#[derive(Default)]
pub struct MuteTapDetector {
    down: bool,
    since: Option<u64>,
}
impl MuteTapDetector {
    pub fn update(&mut self, down: bool, trigger: RadialTrigger, now: u64) -> MuteEvent {
        let previous = std::mem::replace(&mut self.down, down);
        if trigger != RadialTrigger::MuteHold {
            self.since = None;
            return if down && !previous {
                MuteEvent::Tap
            } else {
                MuteEvent::None
            };
        }
        if down && !previous {
            self.since = Some(now);
        }
        if let Some(start) = self.since {
            let elapsed = now.saturating_sub(start);
            if !down || elapsed >= 420_000 {
                self.since = None;
                if elapsed >= 420_000 {
                    return MuteEvent::Open;
                }
                if elapsed < 360_000 {
                    return MuteEvent::Tap;
                }
            }
        }
        MuteEvent::None
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct RadialChanges {
    pub confirm: Option<OutputMode>,
    pub cancelled: bool,
    pub toggle_pause: bool,
    pub toggle_hide: bool,
    pub quick_remap: bool,
    pub save_foreground: bool,
    pub slider: Option<(SliderTarget, f32)>,
}

const SECTORS: [(RadialSector, OutputMode); 5] = [
    (RadialSector::Xbox360, OutputMode::Xbox360),
    (RadialSector::Direct, OutputMode::Direct),
    (RadialSector::VirtualDs5, OutputMode::VirtualDs5),
    (RadialSector::Keyboard, OutputMode::Keyboard),
    (RadialSector::Ds4, OutputMode::Ds4),
];

pub struct RadialSession {
    snapshot: RadialStateSnapshot,
    previous: u32,
    last_us: u64,
    neutral_since: Option<u64>,
    armed: bool,
    slider_armed: bool,
    selected: Option<usize>,
}

impl Default for RadialSession {
    fn default() -> Self {
        // Allocate static hints once. The engine lends this snapshot; it never
        // clones the IPC Vec on the HID thread.
        Self {
            snapshot: RadialStateSnapshot {
                open: false,
                anchor: ScreenAnchor::Center,
                highlighted_sector: RadialSector::None,
                right_stick_angle_deg: 0.0,
                right_stick_magnitude: 0.0,
                slider_target: SliderTarget::Rumble,
                slider_value: 0.0,
                battery: None,
                quick_actions: vec![
                    RadialAction::QuickRemap,
                    RadialAction::TogglePause,
                    RadialAction::ToggleHidePhysical,
                    RadialAction::SaveForForeground,
                    RadialAction::Close,
                ],
            },
            previous: 0,
            last_us: 0,
            neutral_since: None,
            armed: false,
            slider_armed: false,
            selected: None,
        }
    }
}

impl RadialSession {
    pub fn snapshot(&self) -> &RadialStateSnapshot {
        &self.snapshot
    }
    pub(crate) fn set_slider_value(&mut self, value: f32) {
        self.snapshot.slider_value = value.clamp(0.0, Self::maximum(self.snapshot.slider_target));
    }
    pub(crate) fn set_controls(&mut self, anchor: ScreenAnchor, target: SliderTarget, value: f32) {
        self.snapshot.anchor = anchor;
        if self.snapshot.slider_target != target {
            // Require neutral before a held stick can adjust a different parameter.
            self.slider_armed = false;
            self.snapshot.slider_target = target;
            self.snapshot.slider_value = value.clamp(0.0, Self::maximum(target));
        }
    }

    pub fn open(
        &mut self,
        frame: &RawFrame,
        now: u64,
        anchor: ScreenAnchor,
        target: SliderTarget,
        value: f32,
    ) {
        self.snapshot.open = true;
        self.snapshot.anchor = anchor;
        self.snapshot.slider_target = target;
        self.snapshot.slider_value = value.clamp(0.0, Self::maximum(target));
        self.snapshot.highlighted_sector = RadialSector::None;
        self.previous = frame.buttons;
        self.last_us = now;
        self.neutral_since = None;
        self.armed = false;
        self.slider_armed = false;
        self.selected = None;
        self.update(frame, now);
    }
    pub fn close(&mut self) {
        self.snapshot.open = false;
        self.snapshot.highlighted_sector = RadialSector::None;
        self.selected = None;
    }
    fn maximum(target: SliderTarget) -> f32 {
        if target == SliderTarget::A2hGain {
            4.0
        } else {
            100.0
        }
    }
    pub fn update(&mut self, frame: &RawFrame, now: u64) -> RadialChanges {
        let mut changes = RadialChanges::default();
        if !self.snapshot.open {
            return changes;
        }
        let dt = seconds(now.saturating_sub(self.last_us)).min(0.1);
        self.last_us = now;
        let pressed = frame.buttons & !self.previous;
        self.previous = frame.buttons;
        if pressed & CIRCLE != 0 {
            self.close();
            changes.cancelled = true;
            return changes;
        }
        let [x, y] = normalize(frame.rx, frame.ry);
        let radius = x.hypot(y);
        let angle = y.atan2(x);
        self.snapshot.right_stick_angle_deg = angle.to_degrees();
        self.snapshot.right_stick_magnitude = radius.min(1.0);
        let b = frame.battery;
        self.snapshot.battery = (!frame.is_basic_bt && b.percent != 0).then_some(BatteryState {
            percent: b.percent,
            charging: b.charging,
            full: b.full,
        });
        if !self.armed {
            if radius <= 0.25 {
                let start = *self.neutral_since.get_or_insert(now);
                self.armed = now.saturating_sub(start) >= 60_000;
            } else {
                self.neutral_since = None;
            }
        } else if radius >= 0.5 {
            // Centers are -90, -18, 54, 126, 198 degrees. Retain the previous
            // sector for four degrees past a boundary to avoid preview chatter.
            let next = ((angle.to_degrees() + 90.0).rem_euclid(360.0) / 72.0).round() as usize % 5;
            if self.selected.is_none_or(|i| {
                angle_delta(angle, (-90.0 + i as f32 * 72.0).to_radians()).abs()
                    > 40_f32.to_radians()
            }) {
                self.selected = Some(next);
                self.snapshot.highlighted_sector = SECTORS[next].0;
            }
        } else if radius <= 0.25
            && let Some(i) = self.selected
        {
            changes.confirm = Some(SECTORS[i].1);
            self.close();
            return changes;
        }

        let up = -normalize(frame.lx, frame.ly)[1];
        if up.abs() <= 0.25 {
            self.slider_armed = true;
        }
        if self.slider_armed && up.abs() > 0.35 {
            let speed = ((up.abs() - 0.35) / 0.65).powi(2) * up.signum();
            let max = Self::maximum(self.snapshot.slider_target);
            let value = (self.snapshot.slider_value + speed * max * 0.8 * dt).clamp(0.0, max);
            if value != self.snapshot.slider_value {
                self.snapshot.slider_value = value;
                changes.slider = Some((self.snapshot.slider_target, value));
            }
        }
        changes.quick_remap = pressed & R1 != 0;
        changes.toggle_pause = pressed & TRIANGLE != 0;
        changes.toggle_hide = pressed & SQUARE != 0;
        changes.save_foreground = pressed & CROSS != 0;
        changes
    }
}
