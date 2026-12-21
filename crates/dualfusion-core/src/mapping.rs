use crate::{axes::Stick, touchpad::Dial};
use dualfusion_proto::buttons::*;
use serde::{Deserialize, Serialize};

/// Indexed by the bit positions in dualfusion_proto::buttons.
pub const BUTTONS: usize = 24;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonBinding {
    /// None passes the input through; Some(0) disables it.
    pub base: Option<u32>,
    pub combo: Option<u32>,
    pub hold: Option<u32>,
    pub turbo_hz: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonMap {
    pub modifier: u32,
    pub hold_threshold_ms: u16,
    pub bindings: [ButtonBinding; BUTTONS],
}
impl Default for ButtonMap {
    fn default() -> Self {
        Self {
            modifier: 0,
            hold_threshold_ms: 400,
            bindings: [ButtonBinding::default(); BUTTONS],
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Press {
    since: u64,
    target: u32,
    held: bool,
}
#[derive(Default)]
pub struct ButtonMapper {
    active: [Option<Press>; BUTTONS],
}
impl ButtonMapper {
    pub fn update(&mut self, config: &ButtonMap, bits: u32, now_us: u64) -> u32 {
        self.with_triggers(config, bits, [0; 2], now_us).0
    }

    /// Carry analog pressure through remaps. Digital sources and replayed taps
    /// mapped to a trigger mean full pressure; multiple sources take the max.
    pub(crate) fn with_triggers(
        &mut self,
        config: &ButtonMap,
        bits: u32,
        analog: [u8; 2],
        now_us: u64,
    ) -> (u32, [u8; 2]) {
        let combo = config.modifier != 0 && bits & config.modifier == config.modifier;
        let limit = u64::from(config.hold_threshold_ms) * 1000;
        let mut mapped = 0;
        let mut pressure = [0u8; 2];
        let mut emit = |target: u32, value: u8| {
            mapped |= target;
            for (index, button) in [L2, R2].into_iter().enumerate() {
                if target & button != 0 {
                    pressure[index] = pressure[index].max(value);
                }
            }
        };
        for (i, (slot, binding)) in self.active.iter_mut().zip(&config.bindings).enumerate() {
            let source = 1 << i;
            if bits & source == 0 {
                if let Some(press) = slot.take()
                    && let Some(hold) = binding.hold
                    && !press.held
                {
                    // A sparse stream can cross the threshold on the release frame.
                    let target = if now_us.saturating_sub(press.since) < limit {
                        press.target
                    } else {
                        hold
                    };
                    emit(target, 255);
                }
                continue;
            }
            if source & config.modifier != 0 {
                continue;
            }
            // Latch the layer at press time: releasing a modifier cannot change
            // a held combo into an unrelated base-layer press.
            let press = slot.get_or_insert_with(|| Press {
                target: binding
                    .combo
                    .filter(|_| combo)
                    .or(binding.base)
                    .unwrap_or(source),
                since: now_us,
                held: false,
            });
            let elapsed = now_us.saturating_sub(press.since);
            let (target, age) = if let Some(hold) = binding.hold {
                if elapsed < limit {
                    continue;
                }
                press.held = true;
                (hold, elapsed - limit)
            } else {
                (press.target, elapsed)
            };
            if (age % 1_000_000) * u64::from(binding.turbo_hz) % 1_000_000 < 500_000 {
                let amount = match source {
                    L2 => analog[0],
                    R2 => analog[1],
                    _ => 255,
                };
                emit(target, amount);
            }
        }
        (mapped, pressure)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StickMode {
    #[default]
    Off,
    Wasd,
    Arrows,
    Mouse,
    Scroll,
    DialScroll,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum MouseButton {
    Left = 1,
    Right = 2,
    Middle = 4,
    Back = 8,
    Forward = 16,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyBinding {
    Key(u16),
    Mouse(MouseButton),
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyboardConfig {
    pub left: StickMode,
    pub right: StickMode,
    pub bindings: [Option<KeyBinding>; BUTTONS],
}
impl KeyboardConfig {
    pub fn desktop_default() -> Self {
        use KeyBinding::{Key, Mouse};
        let mut config = Self {
            left: StickMode::Wasd,
            right: StickMode::Mouse,
            ..Self::default()
        };
        for (button, key) in [
            (CROSS, Key(28)),
            (CIRCLE, Key(1)),
            (SQUARE, Key(57)),
            (TRIANGLE, Key(15)),
            (R2, Mouse(MouseButton::Left)),
            (L2, Mouse(MouseButton::Right)),
            (R1, Mouse(MouseButton::Middle)),
        ] {
            config.bindings[button.trailing_zeros() as usize] = Some(key);
        }
        config
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesture {
    SwipeLeft,
    SwipeRight,
    SwipeUp,
    SwipeDown,
}

/// Absolute held evdev key/button sets, relative pointer movement and high-res
/// wheel deltas (120 units per detent; positive vertical is up). The backend
/// retains fractional motion and diffs held sets to emit releases.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct KeyboardMouseDelta {
    pub keys: [u64; 12],
    pub mouse_buttons: u8,
    pub dx: f32,
    pub dy: f32,
    pub wheel_x: f32,
    pub wheel_y: f32,
    pub gesture: Option<Gesture>,
}

impl KeyboardMouseDelta {
    pub fn key_down(&self, code: u16) -> bool {
        self.keys
            .get(usize::from(code / 64))
            .is_some_and(|word| word & (1 << (code % 64)) != 0)
    }
    fn key(&mut self, code: u16) {
        if let Some(word) = self.keys.get_mut(usize::from(code / 64)) {
            *word |= 1 << (code % 64);
        }
    }
}

#[derive(Default)]
pub struct KeyboardMapper {
    dials: [Dial; 2],
}
impl KeyboardMapper {
    pub fn apply(
        &mut self,
        config: &KeyboardConfig,
        bits: u32,
        sticks: [Stick; 2],
        dt: f32,
        out: &mut KeyboardMouseDelta,
    ) {
        for (i, key) in config.bindings.iter().enumerate() {
            if bits & (1 << i) != 0 {
                match key {
                    Some(KeyBinding::Key(code)) => out.key(*code),
                    Some(KeyBinding::Mouse(b)) => out.mouse_buttons |= *b as u8,
                    None => {}
                }
            }
        }
        for (i, mode) in [config.left, config.right].into_iter().enumerate() {
            let [x, y] = sticks[i];
            match mode {
                StickMode::Wasd | StickMode::Arrows => {
                    let codes = if mode == StickMode::Wasd {
                        [17, 30, 31, 32]
                    } else {
                        [103, 105, 108, 106]
                    };
                    for (v, code) in [-y, -x, y, x].into_iter().zip(codes) {
                        if v > 0.4 {
                            out.key(code);
                        }
                    }
                }
                StickMode::Mouse => {
                    out.dx += x * dt * 1200.0;
                    out.dy += y * dt * 1200.0;
                }
                StickMode::Scroll => {
                    out.wheel_x += x * dt * 960.0;
                    out.wheel_y -= y * dt * 960.0;
                }
                StickMode::DialScroll => out.wheel_y += self.dials[i].update([x, y], 0.75),
                StickMode::Off => {}
            }
        }
    }
}
