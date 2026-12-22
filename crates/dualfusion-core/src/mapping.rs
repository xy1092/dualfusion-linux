use crate::{axes::Stick, touchpad::Dial};
use dualfusion_proto::buttons::*;
use serde::{Deserialize, Serialize};

/// Indexed by the bit positions in dualfusion_proto::buttons.
pub const BUTTONS: usize = 26;
pub const TOUCH_LEFT: u32 = 1 << 24;
pub const TOUCH_RIGHT: u32 = 1 << 25;
pub const TAP_US: u64 = 45_000;

// Legacy profiles predate the two logical touchpad halves.
fn bindings<'de, D, T>(deserializer: D) -> Result<[T; BUTTONS], D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Copy + Default,
{
    let values = Vec::<T>::deserialize(deserializer)?;
    if !matches!(values.len(), 24 | BUTTONS) {
        return Err(serde::de::Error::custom(
            "expected 24 or 26 button bindings",
        ));
    }
    let mut result = [T::default(); BUTTONS];
    result[..values.len()].copy_from_slice(&values);
    Ok(result)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyAction {
    /// Modifier bits, low to high: Ctrl, Shift, Alt, Super.
    Key {
        key: u16,
        #[serde(default)]
        modifiers: u8,
    },
    Mouse(MouseButton),
}

pub fn valid_key(key: u16) -> bool {
    matches!(key, 1..=0xff | 0x160..=0x21f | 0x224..=0x2bf)
}

impl KeyAction {
    pub fn valid(self) -> bool {
        match self {
            Self::Key { key, modifiers } => valid_key(key) && modifiers < 16,
            Self::Mouse(_) => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChordBinding {
    pub key_a: u8,
    pub key_b: u8,
    #[serde(default)]
    pub target_button: u32,
    pub target_key: Option<KeyAction>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwipeAction {
    #[default]
    None,
    Button(u32),
    Key(KeyAction),
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonBinding {
    /// None passes the input through; Some(0) disables it.
    pub base: Option<u32>,
    pub combo: Option<u32>,
    pub hold: Option<u32>,
    pub turbo_hz: u8,
    pub hybrid_key: Option<KeyAction>,
    pub combo_hybrid: Option<KeyAction>,
    pub hold_hybrid: Option<KeyAction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonMap {
    pub modifier: u32,
    pub hold_threshold_ms: u16,
    #[serde(deserialize_with = "bindings")]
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

impl ButtonMap {
    pub(crate) fn binds(&self, source: u32) -> bool {
        self.modifier & source != 0
            || self.bindings[source.trailing_zeros() as usize] != ButtonBinding::default()
    }
}

#[derive(Default, Clone, Copy)]
struct Target {
    buttons: u32,
    key: Option<KeyAction>,
}
#[derive(Default, Clone, Copy)]
struct Press {
    since: u64,
    target: Target,
    held: bool,
}
#[derive(Default)]
pub struct ButtonMapper {
    active: [Option<Press>; BUTTONS],
    replay: [(u64, Target); BUTTONS],
    latched: u32,
}
impl ButtonMapper {
    pub fn update(&mut self, config: &ButtonMap, bits: u32, now_us: u64) -> u32 {
        self.map(
            config,
            &[],
            bits,
            [255; 2], // Bit-only callers supply digital presses.
            now_us,
            &mut KeyboardMouseDelta::default(),
        )
        .0
    }

    pub(crate) fn map(
        &mut self,
        config: &ButtonMap,
        chords: &[ChordBinding],
        bits: u32,
        analog: [u8; 2],
        now: u64,
        keyboard: &mut KeyboardMouseDelta,
    ) -> (u32, [u8; 2]) {
        let limit = u64::from(config.hold_threshold_ms) * 1000;
        let mut mapped = 0;
        let mut pressure = [0u8; 2];
        let mut emit = |target: Target, value: u8| {
            if let Some(action) = target.key {
                if value >= 128 {
                    keyboard.action(action);
                }
                return;
            }
            mapped |= target.buttons;
            for (index, button) in [L2, R2].into_iter().enumerate() {
                if target.buttons & button != 0 {
                    pressure[index] = pressure[index].max(value);
                }
            }
        };
        // Only digital recognizers use the half-travel threshold. Ordinary
        // trigger remaps still receive the full shaped analog range.
        let mut digital = bits;
        for (source, pressure) in [(L2, analog[0]), (R2, analog[1])] {
            if pressure < 128 {
                digital &= !source;
            }
        }
        self.latched &= digital;
        let mut consumed = 0;
        for chord in chords {
            let pair = (1u32 << chord.key_a) | (1u32 << chord.key_b);
            if pair & consumed == 0 && digital & pair == pair {
                consumed |= pair;
                emit(
                    Target {
                        buttons: chord.target_button,
                        key: chord.target_key,
                    },
                    255,
                );
            }
        }
        self.latched |= consumed;
        let combo =
            config.modifier != 0 && bits & !self.latched & config.modifier == config.modifier;
        for (i, (slot, b)) in self.active.iter_mut().zip(&config.bindings).enumerate() {
            let source = 1 << i;
            let replay = &mut self.replay[i];
            if source & (self.latched | config.modifier) != 0 {
                *slot = None;
                replay.0 = 0;
                continue;
            }
            let hold = Target {
                buttons: b.hold.unwrap_or(0),
                key: b.hold_hybrid,
            };
            let has_hold = b.hold.is_some() || b.hold_hybrid.is_some();
            let down = if has_hold { digital } else { bits };
            if down & source == 0 {
                if let Some(press) = slot.take()
                    && has_hold
                    && !press.held
                {
                    let target = if now.saturating_sub(press.since) < limit {
                        press.target
                    } else {
                        hold
                    };
                    *replay = (now.saturating_add(TAP_US), target);
                }
                if now < replay.0 {
                    emit(replay.1, 255);
                }
                continue;
            }
            replay.0 = 0;
            let press = slot.get_or_insert_with(|| Press {
                target: if combo && (b.combo.is_some() || b.combo_hybrid.is_some()) {
                    Target {
                        buttons: b.combo.unwrap_or(0),
                        key: b.combo_hybrid,
                    }
                } else {
                    Target {
                        buttons: b.base.unwrap_or(source),
                        key: b.hybrid_key,
                    }
                },
                since: now,
                held: false,
            });
            let elapsed = now.saturating_sub(press.since);
            let (target, age) = if has_hold {
                if elapsed < limit {
                    continue;
                }
                press.held = true;
                (hold, elapsed - limit)
            } else {
                (press.target, elapsed)
            };
            if (age % 1_000_000) * u64::from(b.turbo_hz) % 1_000_000 < 500_000 {
                emit(
                    target,
                    match source {
                        L2 => analog[0],
                        R2 => analog[1],
                        _ => 255,
                    },
                );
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
    #[serde(deserialize_with = "bindings")]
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
    pub fn action(&mut self, action: KeyAction) {
        match action {
            KeyAction::Mouse(b) => self.mouse_buttons |= b as u8,
            KeyAction::Key { key, modifiers } => {
                for (i, code) in [29, 42, 56, 125].into_iter().enumerate() {
                    if modifiers & (1 << i) != 0 {
                        self.key(code);
                    }
                }
                self.key(key);
            }
        }
    }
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
