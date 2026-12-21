//! Profile storage is intentionally off the input thread. A single writer owns
//! the directory; readers always see a complete current or previous document.
use crate::{
    OutputMode, Transport,
    axes::{StickConfig, TriggerConfig},
    gyro::GyroConfig,
    mapping::{ButtonMap, KeyboardConfig},
    radial::RadialTrigger,
    touchpad::TouchpadConfig,
};
pub use dualfusion_ipc::AudioToHapticsConfig;
use dualfusion_ipc::{ScreenAnchor, SliderTarget};
use dualfusion_proto::AdaptiveTriggerEffect;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LightbarMode {
    Off,
    Blue,
    Emerald,
    Purple,
    Red,
    CustomRgb(u8, u8, u8),
    BatteryGradient,
}
impl LightbarMode {
    pub fn rgb(self, battery: u8) -> [u8; 3] {
        match self {
            Self::Off => [0; 3],
            Self::Blue => [37, 99, 235],
            Self::Emerald => [16, 185, 129],
            Self::Purple => [147, 51, 234],
            Self::Red => [255, 0, 0],
            Self::CustomRgb(r, g, b) => [r, g, b],
            Self::BatteryGradient => {
                let green = (u16::from(battery.min(100)) * 255 / 100) as u8;
                [255 - green, green, 0]
            }
        }
    }
}

// Keep the protocol crate serde-free; its enum is also the runtime type.
#[derive(Serialize, Deserialize)]
#[serde(remote = "AdaptiveTriggerEffect")]
enum EffectWire {
    Off,
    Feedback {
        start_pos: u8,
        force: u8,
    },
    Weapon {
        start_pos: u8,
        end_pos: u8,
        force: u8,
    },
    Vibration {
        frequency_hz: u8,
        amplitude: u8,
        start_pos: u8,
    },
    MultiFeedback {
        strengths: [u8; 10],
    },
    /// Linear ramp over inclusive zones 0..=9. Invalid spans release the trigger.
    SlopeFeedback {
        start_pos: u8,
        end_pos: u8,
        start_force: u8,
        end_force: u8,
    },
    MultiVibration {
        amplitudes: [u8; 10],
        frequency_hz: u8,
    },
    Raw([u8; 11]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdaptiveTriggerProfile {
    pub sync: bool,
    #[serde(with = "EffectWire")]
    pub left: AdaptiveTriggerEffect,
    #[serde(with = "EffectWire")]
    pub right: AdaptiveTriggerEffect,
}
impl Default for AdaptiveTriggerProfile {
    fn default() -> Self {
        Self {
            sync: true,
            left: AdaptiveTriggerEffect::Off,
            right: AdaptiveTriggerEffect::Off,
        }
    }
}
impl AdaptiveTriggerProfile {
    pub fn effects(&self, global: Option<&Self>) -> [AdaptiveTriggerEffect; 2] {
        let active = global.unwrap_or(self);
        [
            active.left,
            if active.sync {
                active.left
            } else {
                active.right
            },
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub is_global: bool,
    pub steam_app_ids: Vec<u32>,
    pub niri_app_ids: Vec<String>,
    pub process_names: Vec<String>,
    pub foreground_only: bool,
    pub wired_mode: OutputMode,
    pub bt_mode: OutputMode,
    pub rumble_percent: u8,
    pub speaker_volume: i8,
    pub lightbar_mode: LightbarMode,
    pub adaptive_triggers: AdaptiveTriggerProfile,
    pub left_stick: StickConfig,
    pub right_stick: StickConfig,
    pub swap_sticks: bool,
    pub l2_trigger: TriggerConfig,
    pub r2_trigger: TriggerConfig,
    pub gyro: GyroConfig,
    pub touchpad: TouchpadConfig,
    pub keyboard_preset: KeyboardConfig,
    pub button_map: ButtonMap,
    pub audio_to_haptics: AudioToHapticsConfig,
    pub radial_trigger: RadialTrigger,
    pub anchor: ScreenAnchor,
    pub slider_target: SliderTarget,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            id: "global".into(),
            name: "Global".into(),
            is_global: true,
            steam_app_ids: vec![],
            niri_app_ids: vec![],
            process_names: vec![],
            foreground_only: false,
            wired_mode: OutputMode::Direct,
            bt_mode: OutputMode::VirtualDs5,
            rumble_percent: 100,
            speaker_volume: -1,
            lightbar_mode: LightbarMode::Blue,
            adaptive_triggers: AdaptiveTriggerProfile::default(),
            left_stick: StickConfig::default(),
            right_stick: StickConfig::default(),
            swap_sticks: false,
            l2_trigger: TriggerConfig::default(),
            r2_trigger: TriggerConfig::default(),
            gyro: GyroConfig::default(),
            touchpad: TouchpadConfig::default(),
            keyboard_preset: KeyboardConfig::desktop_default(),
            button_map: ButtonMap::default(),
            audio_to_haptics: AudioToHapticsConfig {
                enabled: false,
                gain: 1.0,
                lowpass_hz: 180,
                highpass_hz: Some(25),
                threshold: 0.02,
                stereo_separation: Some(1.0),
            },
            radial_trigger: RadialTrigger::MuteHold,
            anchor: ScreenAnchor::Center,
            slider_target: SliderTarget::Rumble,
        }
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct AppIdentity<'a> {
    pub steam_app_id: Option<u32>,
    pub niri_app_id: Option<&'a str>,
    pub process_name: Option<&'a str>,
}
impl Profile {
    pub fn mode(&self, transport: Transport) -> OutputMode {
        match transport {
            Transport::Usb => self.wired_mode,
            Transport::Bluetooth => self.bt_mode,
        }
    }
    pub fn set_mode(&mut self, transport: Transport, mode: OutputMode) {
        match transport {
            Transport::Usb => self.wired_mode = mode,
            Transport::Bluetooth => self.bt_mode = mode,
        }
    }
    fn matches(&self, app: &AppIdentity<'_>) -> bool {
        app.steam_app_id
            .is_some_and(|id| self.steam_app_ids.contains(&id))
            || app
                .niri_app_id
                .is_some_and(|id| self.niri_app_ids.iter().any(|m| m == id))
            || app
                .process_name
                .is_some_and(|name| self.process_names.iter().any(|m| m == name))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileStore {
    pub profiles: Vec<Profile>,
}
impl Default for ProfileStore {
    fn default() -> Self {
        Self {
            profiles: vec![Profile::default()],
        }
    }
}
impl ProfileStore {
    /// Within each priority class, the first configured profile wins.
    pub fn resolve(
        &self,
        foreground: Option<&AppIdentity<'_>>,
        resident: &[AppIdentity<'_>],
    ) -> Option<&Profile> {
        let games = self.profiles.iter().filter(|p| !p.is_global);
        foreground
            .and_then(|app| games.clone().find(|p| p.matches(app)))
            .or_else(|| {
                games
                    .clone()
                    .find(|p| !p.foreground_only && resident.iter().any(|app| p.matches(app)))
            })
            .or_else(|| self.profiles.iter().find(|p| p.is_global))
    }

    fn validate(&self) -> io::Result<()> {
        let bad = |msg| io::Error::new(io::ErrorKind::InvalidData, msg);
        if self.profiles.iter().filter(|p| p.is_global).count() != 1 {
            return Err(bad("exactly one global profile is required"));
        }
        for (i, p) in self.profiles.iter().enumerate() {
            if p.id.is_empty() || self.profiles[..i].iter().any(|other| other.id == p.id) {
                return Err(bad("empty or duplicate profile id"));
            }
            if p.rumble_percent > 100
                || !(-1..=100).contains(&p.speaker_volume)
                || !(20..=250).contains(&p.touchpad.sensitivity_percent)
                || p.touchpad.inertia_percent > 100
                || !(0.0..=0.5).contains(&p.left_stick.deadzone)
                || !(0.0..=0.5).contains(&p.right_stick.deadzone)
            {
                return Err(bad("profile control out of range"));
            }
        }
        Ok(())
    }

    fn read(path: &Path) -> io::Result<Self> {
        let store: Self = serde_json::from_reader(fs::File::open(path)?)?;
        store.validate()?;
        Ok(store)
    }

    pub fn load(dir: impl AsRef<Path>) -> io::Result<Self> {
        let dir = dir.as_ref();
        Self::read(&dir.join("profiles.json"))
            .or_else(|error| Self::read(&dir.join("profiles.json.bak")).map_err(|_| error))
    }

    pub fn save(&self, dir: impl AsRef<Path>) -> io::Result<()> {
        self.validate()?;
        let dir = dir.as_ref();
        fs::create_dir_all(dir)?;
        let path = dir.join("profiles.json");
        let temp = dir.join("profiles.json.tmp");
        // serde_json encodes non-finite floats as null. Reject lossy settings
        // before touching disk, including Some(NaN) in optional DSP fields.
        let mut json = serde_json::to_vec_pretty(self)?;
        if serde_json::from_slice::<Self>(&json)? != *self {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "lossy profile serialization",
            ));
        }
        json.push(b'\n');
        let mut file = fs::File::create(&temp)?;
        file.write_all(&json)?;
        file.sync_all()?;
        // Never replace a usable backup with a malformed primary after recovery.
        if Self::read(&path).is_ok() {
            fs::copy(&path, dir.join("profiles.json.bak"))?;
        }
        fs::rename(temp, path)?;
        fs::File::open(dir)?.sync_all()
    }
}
