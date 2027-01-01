use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlyoutAnchor {
    Auto,
    BottomRight,
    TopRight,
    BottomLeft,
    TopLeft,
    BottomCenter,
    TopCenter,
    Center,
}

impl FlyoutAnchor {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "auto" | "tray" => Some(Self::Auto),
            "bottom_right" => Some(Self::BottomRight),
            "top_right" => Some(Self::TopRight),
            "bottom_left" => Some(Self::BottomLeft),
            "top_left" => Some(Self::TopLeft),
            "bottom_center" => Some(Self::BottomCenter),
            "top_center" => Some(Self::TopCenter),
            "center" => Some(Self::Center),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::BottomRight => "bottom_right",
            Self::TopRight => "top_right",
            Self::BottomLeft => "bottom_left",
            Self::TopLeft => "top_left",
            Self::BottomCenter => "bottom_center",
            Self::TopCenter => "top_center",
            Self::Center => "center",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct DesktopPrefs {
    #[serde(default = "default_anchor")]
    pub anchor: FlyoutAnchor,
    #[serde(default)]
    pub light_theme: bool,
}

fn default_anchor() -> FlyoutAnchor {
    FlyoutAnchor::Auto
}

impl Default for DesktopPrefs {
    fn default() -> Self {
        Self {
            anchor: default_anchor(),
            light_theme: false,
        }
    }
}

pub fn prefs_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("dualfusion").join("desktop.json")
}

pub fn load_prefs() -> DesktopPrefs {
    let path = prefs_path();
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<DesktopPrefs>(&s).ok())
        .unwrap_or_default()
}

pub fn save_prefs(prefs: DesktopPrefs) {
    let path = prefs_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&prefs) {
        let _ = fs::write(path, json);
    }
}
