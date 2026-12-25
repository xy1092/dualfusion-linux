pub use crate::mapping::SwipeAction;
use crate::{
    axes::{Stick, angle_delta},
    mapping::{Gesture, KeyboardMouseDelta, MouseButton, TAP_US},
    seconds,
};
use dualfusion_proto::TouchPoint;
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TouchpadMode {
    #[default]
    Native,
    Mouse,
    DialScroll,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DialRegion {
    #[default]
    Full,
    Left,
    Right,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TouchpadConfig {
    pub mode: TouchpadMode,
    pub sensitivity_percent: u16,
    pub inertia_percent: u8,
    pub tap_to_click: bool,
    pub two_finger_right_click: bool,
    pub two_finger_scroll: bool,
    pub dial_region: DialRegion,
    /// Emit one directional hook per two-finger swipe, never call a compositor here.
    pub gestures: bool,
    /// Up, down, left, right.
    pub swipe_targets: [SwipeAction; 4],
    pub touch_split_click: bool,
}
impl Default for TouchpadConfig {
    fn default() -> Self {
        Self {
            mode: TouchpadMode::Native,
            sensitivity_percent: 100,
            inertia_percent: 40,
            tap_to_click: true,
            two_finger_right_click: true,
            two_finger_scroll: true,
            dial_region: DialRegion::Full,
            gestures: false,
            swipe_targets: [SwipeAction::None; 4],
            touch_split_click: false,
        }
    }
}

#[derive(Default)]
pub(crate) struct Dial(Option<f32>);
impl Dial {
    pub fn update(&mut self, [x, y]: Stick, min_radius: f32) -> f32 {
        if x.hypot(y) < min_radius {
            self.0 = None;
            return 0.0;
        }
        let theta = y.atan2(x);
        // Positive angles are clockwise in screen coordinates. 12 detents/revolution.
        self.0
            .replace(theta)
            .map_or(0.0, |prev| -angle_delta(theta, prev).to_degrees() * 4.0)
    }
}

#[derive(Default)]
pub(crate) struct Swipe {
    start: Option<TouchPoint>,
    fired: bool,
    pulse: SwipeAction,
    until: u64,
}
impl Swipe {
    pub fn update(
        &mut self,
        cfg: &TouchpadConfig,
        points: [TouchPoint; 2],
        click: bool,
        gesture: Option<Gesture>,
        now: u64,
    ) -> SwipeAction {
        let mut direction = gesture;
        let mut contacts = points.into_iter().filter(|p| p.active);
        if cfg.mode != TouchpadMode::Mouse
            && !click
            && let Some(p) = contacts.next()
            && contacts.next().is_none()
        {
            if let Some(start) = self.start.filter(|s| s.id == p.id) {
                if !self.fired {
                    let dx = i32::from(p.x) - i32::from(start.x);
                    let dy = i32::from(p.y) - i32::from(start.y);
                    if dx.abs() >= 280 && dx.abs() * 5 >= dy.abs() * 9 {
                        direction = Some(if dx < 0 {
                            Gesture::SwipeLeft
                        } else {
                            Gesture::SwipeRight
                        });
                    } else if dy.abs() >= 240 && dy.abs() * 5 >= dx.abs() * 9 {
                        direction = Some(if dy < 0 {
                            Gesture::SwipeUp
                        } else {
                            Gesture::SwipeDown
                        });
                    }
                    self.fired = direction.is_some();
                }
            } else {
                self.start = Some(p);
                self.fired = false;
            }
        } else {
            self.start = None;
        }
        if let Some(dir) = direction {
            let index = match dir {
                Gesture::SwipeUp => 0,
                Gesture::SwipeDown => 1,
                Gesture::SwipeLeft => 2,
                Gesture::SwipeRight => 3,
            };
            self.pulse = cfg.swipe_targets[index];
            self.until = now.saturating_add(TAP_US);
        }
        if now < self.until {
            self.pulse
        } else {
            SwipeAction::None
        }
    }
}

const TOUCHDOWN_DEADBAND: f32 = 26.0;
const SPIKE_FAST_DT: f32 = 0.008;
const SPIKE_FAST_MAX: f32 = 180.0;
const SPIKE_HARD_MAX: f32 = 260.0;
const EDGE_MARGIN_X: u16 = 64;
const EDGE_MARGIN_Y: u16 = 48;
const PAD_WIDTH: u16 = 1920;
const PAD_HEIGHT: u16 = 1080;

fn in_edge_guard(p: TouchPoint) -> bool {
    p.x < EDGE_MARGIN_X
        || p.x > PAD_WIDTH - EDGE_MARGIN_X
        || p.y < EDGE_MARGIN_Y
        || p.y > PAD_HEIGHT - EDGE_MARGIN_Y
}

#[derive(Default)]
pub struct Touchpad {
    previous: [TouchPoint; 2],
    last_us: Option<u64>,
    pressed: Option<MouseButton>,
    lock_until: u64,
    tap_start: Option<u64>,
    anchor: Option<[f32; 2]>,
    moving: bool,
    ignored_edge: bool,
    two_fingers: bool,
    motion: f32,
    velocity: Stick,
    dial: Dial,
    dial_center: Option<f32>,
    swipe: Stick,
    gesture_sent: bool,
}

impl Touchpad {
    pub(crate) fn cancel_tap(&mut self) {
        self.tap_start = None;
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn update(
        &mut self,
        cfg: &TouchpadConfig,
        mut points: [TouchPoint; 2],
        click: bool,
        now: u64,
    ) -> KeyboardMouseDelta {
        let mut out = KeyboardMouseDelta::default();
        if cfg.mode == TouchpadMode::Native {
            self.reset();
            return out;
        }
        let dt = seconds(
            self.last_us
                .replace(now)
                .map_or(0, |t| now.saturating_sub(t)),
        );
        // HID slots may swap or leave slot 0 empty. Compare IDs, not slot numbers.
        if !points[0].active || (points[1].active && points[1].id < points[0].id) {
            points.swap(0, 1);
        }
        let prev = std::mem::replace(&mut self.previous, points);
        if click {
            if self.pressed.is_none() {
                self.lock_until = now.saturating_add(45_000);
            }
            let key = *self.pressed.get_or_insert_with(|| {
                if points[1].active || (points[0].active && points[0].x >= 1280) {
                    MouseButton::Right
                } else {
                    MouseButton::Left
                }
            });
            out.mouse_buttons = key as u8;
            self.velocity = [0.0; 2];
            self.tap_start = None;
        } else {
            self.pressed = None;
        }
        if !points[0].active {
            self.dial = Dial::default();
            self.dial_center = None;
            self.anchor = None;
            self.moving = false;
            let was_ignored = std::mem::take(&mut self.ignored_edge);
            if !was_ignored
                && let Some(start) = self.tap_start.take()
                && now.saturating_sub(start) <= 200_000
                && self.motion <= 25.0
            {
                if self.two_fingers && cfg.two_finger_right_click {
                    out.mouse_buttons = MouseButton::Right as u8;
                } else if !self.two_fingers && cfg.tap_to_click {
                    out.mouse_buttons = MouseButton::Left as u8;
                }
            } else {
                self.tap_start = None;
            }
            if out.mouse_buttons != 0 || now < self.lock_until || cfg.inertia_percent == 0 {
                self.velocity = [0.0; 2];
            } else {
                let tau = f32::from(cfg.inertia_percent.min(100)) * 0.003;
                let decay = (-dt / tau).exp();
                let distance = tau * (1.0 - decay);
                out.dx = self.velocity[0] * distance;
                out.dy = self.velocity[1] * distance;
                self.velocity = self.velocity.map(|v| {
                    if (v * decay).abs() < 1.0 {
                        0.0
                    } else {
                        v * decay
                    }
                });
            }
            return out;
        }
        let two = points[1].active;
        let same = points
            .iter()
            .zip(prev)
            .all(|(p, q)| p.active == q.active && (!p.active || p.id == q.id));
        if !same {
            self.velocity = [0.0; 2];
            self.dial = Dial::default();
            self.swipe = [0.0; 2];
            if !prev[0].active {
                self.motion = 0.0;
                self.ignored_edge =
                    !click && !two && cfg.mode == TouchpadMode::Mouse && in_edge_guard(points[0]);
                self.anchor = Some([f32::from(points[0].x), f32::from(points[0].y)]);
                self.moving = click;
                self.tap_start = (!click
                    && !self.ignored_edge
                    && now >= self.lock_until
                    && cfg.mode == TouchpadMode::Mouse)
                    .then_some(now);
                self.two_fingers = false;
                self.gesture_sent = false;
                let x = points[0].x;
                self.dial_center = match cfg.dial_region {
                    DialRegion::Full => Some(960.0),
                    DialRegion::Left if x < 960 => Some(480.0),
                    DialRegion::Right if x >= 960 => Some(1440.0),
                    _ => None,
                };
            } else if two == prev[1].active
                || !points
                    .iter()
                    .any(|p| p.active && prev.iter().any(|q| q.active && q.id == p.id))
            {
                self.tap_start = None;
                self.anchor = Some([f32::from(points[0].x), f32::from(points[0].y)]);
                self.moving = click;
            }
            self.two_fingers |= two;
        }
        // Ignore accidental bezel grazes until the finger lifts or explicitly clicks.
        if self.ignored_edge && !click {
            return out;
        }
        if click {
            self.ignored_edge = false;
            self.moving = true;
        }
        // A long hold becomes a drag after the initial stabilization period.
        if now < self.lock_until || (click && two) {
            self.dial = Dial::default();
            return out;
        }
        let gain = f32::from(cfg.sensitivity_percent.clamp(20, 250)) / 100.0;
        if !click
            && !two
            && cfg.mode == TouchpadMode::DialScroll
            && let Some(cx) = self.dial_center
        {
            let p = points[0];
            out.wheel_y = self
                .dial
                .update([f32::from(p.x) - cx, f32::from(p.y) - 540.0], 80.0)
                * gain;
            return out;
        }
        if !same {
            return out;
        }
        let mut delta = [0.0; 2];
        for (p, q) in points.iter().zip(prev).filter(|(p, _)| p.active) {
            let x = f32::from(p.x) - f32::from(q.x);
            let y = f32::from(p.y) - f32::from(q.y);
            self.motion += x.hypot(y);
            delta[0] += x;
            delta[1] += y;
        }
        let [x, y] = delta;
        if two {
            if cfg.two_finger_scroll {
                out.wheel_x = x * 0.5 * gain;
                out.wheel_y = -y * 0.5 * gain;
            }
            self.swipe[0] += x * 0.5;
            self.swipe[1] += y * 0.5;
            let [sx, sy] = self.swipe;
            if cfg.gestures && !self.gesture_sent && sx.abs().max(sy.abs()) >= 300.0 {
                self.gesture_sent = true;
                out.gesture = Some(if sx.abs() > sy.abs() {
                    if sx > 0.0 {
                        Gesture::SwipeRight
                    } else {
                        Gesture::SwipeLeft
                    }
                } else if sy > 0.0 {
                    Gesture::SwipeDown
                } else {
                    Gesture::SwipeUp
                });
            }
        } else {
            let step = x.hypot(y);
            if (dt > 0.0 && dt <= SPIKE_FAST_DT && step > SPIKE_FAST_MAX) || step > SPIKE_HARD_MAX {
                self.velocity = [0.0; 2];
                self.anchor = Some([f32::from(points[0].x), f32::from(points[0].y)]);
                return out;
            }
            if !self.moving {
                let [ax, ay] = self
                    .anchor
                    .unwrap_or([f32::from(points[0].x), f32::from(points[0].y)]);
                let dist = (f32::from(points[0].x) - ax).hypot(f32::from(points[0].y) - ay);
                if dist <= TOUCHDOWN_DEADBAND {
                    return out;
                }
                self.moving = true;
            }
            out.dx = x * gain;
            out.dy = y * gain;
            if !click && dt > 0.0 {
                let weight = 1.0 - (-dt / 0.02).exp();
                for (v, d) in self.velocity.iter_mut().zip([out.dx, out.dy]) {
                    *v += weight * (d / dt - *v);
                }
            }
        }
        out
    }
}
