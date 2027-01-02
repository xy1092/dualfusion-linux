use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use dualflux_desktop::ipc;
use gtk4::glib;
use serde_json::{Value, json};

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct ModeInfo {
    pub key: &'static str,
    pub zh: &'static str,
    pub short_zh: &'static str,
    pub code: &'static str,
    pub led_name: &'static str,
    pub en: &'static str,
    pub color_hex: &'static str,
    pub ink_soft: &'static str,
    pub mist_rgb: &'static str,
    pub rgb: (f64, f64, f64),
    pub hi_rgb: (f64, f64, f64),
}

/// Calibrated Nothing OS 3.0 protocol hues (zero neon glare).
pub const ARC_MODES: &[ModeInfo] = &[
    ModeInfo {
        key: "xbox360",
        zh: "Xbox 360",
        short_zh: "Xbox",
        code: "X360",
        led_name: "XBOX 360",
        en: "Xbox 360",
        color_hex: "#79C99B",
        ink_soft: "#9CE0B8",
        mist_rgb: "121, 201, 155",
        rgb: (0.475, 0.788, 0.608),
        hi_rgb: (0.710, 0.925, 0.796),
    },
    ModeInfo {
        key: "direct",
        zh: "原生直连",
        short_zh: "直连",
        code: "DIR",
        led_name: "原生直连",
        en: "Native Direct",
        color_hex: "#73C6CC",
        ink_soft: "#96DFE4",
        mist_rgb: "115, 198, 204",
        rgb: (0.451, 0.776, 0.800),
        hi_rgb: (0.698, 0.925, 0.937),
    },
    ModeInfo {
        key: "virtual_ds5",
        zh: "虚拟 DS5",
        short_zh: "DS5",
        code: "DS5",
        led_name: "虚拟 DS5",
        en: "Virtual DS5",
        color_hex: "#8EA9F0",
        ink_soft: "#B0C5FA",
        mist_rgb: "142, 169, 240",
        rgb: (0.557, 0.663, 0.941),
        hi_rgb: (0.780, 0.839, 1.000),
    },
    ModeInfo {
        key: "keyboard",
        zh: "键鼠映射",
        short_zh: "键鼠",
        code: "KBM",
        led_name: "键鼠映射",
        en: "Keyboard",
        color_hex: "#D9A66C",
        ink_soft: "#ECC392",
        mist_rgb: "217, 166, 108",
        rgb: (0.851, 0.651, 0.424),
        hi_rgb: (0.957, 0.835, 0.682),
    },
    ModeInfo {
        key: "ds4",
        zh: "虚拟 DS4",
        short_zh: "DS4",
        code: "DS4",
        led_name: "虚拟 DS4",
        en: "DualShock 4",
        color_hex: "#D68298",
        ink_soft: "#EBA6B8",
        mist_rgb: "214, 130, 152",
        rgb: (0.839, 0.510, 0.596),
        hi_rgb: (0.949, 0.737, 0.796),
    },
];

pub fn mode_info(key: &str) -> &'static ModeInfo {
    ARC_MODES
        .iter()
        .find(|m| m.key == key)
        .unwrap_or(&ARC_MODES[1])
}

#[derive(Clone, Debug, Default)]
pub struct AppData {
    pub state: Option<Value>,
    pub profile: Option<Value>,
    pub profiles: Vec<(String, String, bool)>,
    pub settings: Option<Value>,
    pub poll_info: Option<Value>,
    pub error: Option<String>,
}

#[allow(dead_code)]
impl AppData {
    pub fn online(&self) -> bool {
        self.state
            .as_ref()
            .and_then(|s| s.get("model"))
            .and_then(Value::as_str)
            .is_some_and(|m| m != "none")
    }

    pub fn is_edge(&self) -> bool {
        self.state
            .as_ref()
            .and_then(|s| s.get("model"))
            .and_then(Value::as_str)
            == Some("dualsense_edge")
    }

    pub fn effective_mode(&self) -> &str {
        self.state
            .as_ref()
            .and_then(|s| s.get("effective_mode"))
            .and_then(Value::as_str)
            .unwrap_or("direct")
    }

    pub fn transport(&self) -> &str {
        self.state
            .as_ref()
            .and_then(|s| s.get("transport"))
            .and_then(Value::as_str)
            .unwrap_or("")
    }

    pub fn hz(&self) -> u64 {
        self.state
            .as_ref()
            .and_then(|s| s.pointer("/polling/hz"))
            .and_then(Value::as_u64)
            .or_else(|| {
                self.poll_info
                    .as_ref()
                    .and_then(|p| p.get("measured_hz"))
                    .and_then(Value::as_u64)
            })
            .unwrap_or(0)
    }

    pub fn battery(&self) -> Option<(u64, bool)> {
        let s = self.state.as_ref()?;
        let pct = s.pointer("/battery/percent")?.as_u64()?;
        let chg = s
            .pointer("/battery/charging")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Some((pct, chg))
    }

    pub fn hide_physical(&self) -> bool {
        self.state
            .as_ref()
            .and_then(|s| s.get("hide_physical"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn isolation_degraded(&self) -> bool {
        self.state
            .as_ref()
            .and_then(|s| s.get("isolation_degraded"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn paused(&self) -> bool {
        self.state
            .as_ref()
            .and_then(|s| s.get("paused"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn muted(&self) -> bool {
        self.state
            .as_ref()
            .and_then(|s| s.get("muted"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn mute_target(&self) -> Value {
        self.state
            .as_ref()
            .and_then(|s| s.get("mute_target"))
            .cloned()
            .unwrap_or_else(|| json!("controller"))
    }

    pub fn rumble_percent(&self) -> u64 {
        self.state
            .as_ref()
            .and_then(|s| s.get("rumble_percent"))
            .and_then(Value::as_u64)
            .unwrap_or(100)
    }

    pub fn speaker_volume(&self) -> i64 {
        self.state
            .as_ref()
            .and_then(|s| s.get("speaker_volume"))
            .and_then(Value::as_i64)
            .unwrap_or(-1)
    }

    pub fn a2h_enabled(&self) -> bool {
        self.state
            .as_ref()
            .and_then(|s| s.pointer("/audio_to_haptics/enabled"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn touchpad_enabled(&self) -> bool {
        self.profile
            .as_ref()
            .and_then(|p| p.pointer("/touchpad/mode"))
            .and_then(Value::as_str)
            .is_some_and(|m| m != "Native")
    }

    pub fn touchpad_mode(&self) -> Option<&str> {
        self.profile
            .as_ref()
            .and_then(|p| p.pointer("/touchpad/mode"))
            .and_then(Value::as_str)
    }

    pub fn touchpad_sens(&self) -> u64 {
        self.profile
            .as_ref()
            .and_then(|p| p.pointer("/touchpad/sensitivity_percent"))
            .and_then(Value::as_u64)
            .unwrap_or(100)
    }

    pub fn gyro_enabled(&self) -> bool {
        self.profile
            .as_ref()
            .and_then(|p| p.pointer("/gyro/mode"))
            .and_then(Value::as_str)
            .is_some_and(|m| m != "Off")
    }

    pub fn gyro_mode(&self) -> Option<&str> {
        self.profile
            .as_ref()
            .and_then(|p| p.pointer("/gyro/mode"))
            .and_then(Value::as_str)
    }

    pub fn gyro_sens(&self) -> u64 {
        self.profile
            .as_ref()
            .and_then(|p| p.pointer("/gyro/sensitivity"))
            .and_then(Value::as_f64)
            .map(|s| (s * 100.0).round().max(0.0) as u64)
            .unwrap_or(100)
    }

    pub fn has_global_triggers(&self) -> bool {
        self.state
            .as_ref()
            .and_then(|s| s.get("global_triggers"))
            .is_some_and(|v| !v.is_null())
    }

    pub fn active_triggers_value(&self) -> Option<&Value> {
        self.state
            .as_ref()
            .and_then(|s| s.get("global_triggers"))
            .filter(|v| !v.is_null())
            .or_else(|| {
                self.profile
                    .as_ref()
                    .and_then(|p| p.get("adaptive_triggers"))
            })
    }

    pub fn trigger_enabled(&self) -> bool {
        let Some(pair) = self.active_triggers_value() else {
            return false;
        };
        let is_on = |side: &str| {
            pair.get(side)
                .is_some_and(|v| !v.is_null() && v.as_str() != Some("Off"))
        };
        is_on("left") || is_on("right")
    }

    pub fn trigger_badge(&self) -> String {
        let Some(pair) = self.active_triggers_value() else {
            return "OFF".into();
        };
        let v = pair
            .get("left")
            .filter(|v| v.as_str() != Some("Off"))
            .or_else(|| pair.get("right"));
        let Some(v) = v else {
            return "OFF".into();
        };
        if v.is_null() || v.as_str() == Some("Off") {
            return "OFF".into();
        }
        if let Some(obj) = v.as_object()
            && let Some((k, inner)) = obj.iter().next()
        {
            if let Some(f) = inner
                .get("strength")
                .or_else(|| inner.get("force"))
                .and_then(Value::as_u64)
            {
                return format!("{}%", ((f * 100) / 8).min(100));
            }
            return match k.as_str() {
                "Feedback" => "FEED".into(),
                "Weapon" => "WALL".into(),
                "Bow" => "BOW".into(),
                "SlopeFeedback" => "SLOP".into(),
                "Vibration" => "VIB".into(),
                _ => "ON".into(),
            };
        }
        "ON".into()
    }

    pub fn lightbar_enabled(&self) -> bool {
        self.profile
            .as_ref()
            .and_then(|p| p.get("lightbar_mode"))
            .is_none_or(|v| v.as_str() != Some("Off"))
    }

    pub fn lightbar_hex(&self) -> String {
        let Some(lm) = self.profile.as_ref().and_then(|p| p.get("lightbar_mode")) else {
            return mode_info(self.effective_mode()).color_hex.to_string();
        };
        if let Some(rgb) = lm.get("CustomRgb").and_then(Value::as_array)
            && rgb.len() == 3
        {
            let r = rgb[0].as_u64().unwrap_or(142).min(255);
            let g = rgb[1].as_u64().unwrap_or(169).min(255);
            let b = rgb[2].as_u64().unwrap_or(240).min(255);
            return format!("#{r:02X}{g:02X}{b:02X}");
        }
        match lm.as_str() {
            Some("Off") => "#4A5060".to_string(),
            Some("Blue") => "#2563EB".to_string(),
            Some("Emerald") => "#10B981".to_string(),
            Some("Purple") => "#9333EA".to_string(),
            Some("Red") => "#EF4444".to_string(),
            Some("BatteryGradient") => {
                let pct = self.battery().map(|(p, _)| p.min(100)).unwrap_or(80);
                let g = (pct * 255 / 100) as u8;
                let r = 255u8.saturating_sub(g);
                format!("#{r:02X}{g:02X}00")
            }
            _ => mode_info(self.effective_mode()).color_hex.to_string(),
        }
    }

    pub fn profile_id(&self) -> String {
        self.profile
            .as_ref()
            .and_then(|p| p.get("id"))
            .and_then(Value::as_str)
            .or_else(|| {
                self.state
                    .as_ref()
                    .and_then(|s| s.get("active_profile_id"))
                    .and_then(Value::as_str)
            })
            .unwrap_or("global")
            .to_string()
    }

    pub fn profile_name(&self) -> String {
        self.profile
            .as_ref()
            .and_then(|p| p.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("Global")
            .to_string()
    }

    pub fn oc_enabled(&self) -> bool {
        self.poll_info
            .as_ref()
            .and_then(|p| p.get("active_module_jspoll"))
            .and_then(Value::as_u64)
            == Some(1)
    }

    pub fn oc_can_toggle(&self) -> bool {
        self.poll_info
            .as_ref()
            .and_then(|p| p.get("can_toggle"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
            || self
                .poll_info
                .as_ref()
                .and_then(|p| p.get("simulated"))
                .and_then(Value::as_bool)
                .unwrap_or(false)
    }

    pub fn english(&self) -> bool {
        match self
            .settings
            .as_ref()
            .and_then(|s| s.get("language"))
            .and_then(Value::as_str)
        {
            Some("en") => true,
            Some("zh_cn") => false,
            _ => std::env::var("LANG")
                .map(|l| !l.to_ascii_lowercase().starts_with("zh"))
                .unwrap_or(false),
        }
    }

    pub fn accent_preset(&self) -> &str {
        self.settings
            .as_ref()
            .and_then(|s| s.get("accent_preset"))
            .and_then(Value::as_str)
            .unwrap_or("champagne")
    }

    pub fn surface_style(&self) -> &str {
        self.settings
            .as_ref()
            .and_then(|s| s.get("surface_style"))
            .and_then(Value::as_str)
            .unwrap_or("solid")
    }

    pub fn ui_scale(&self) -> &str {
        self.settings
            .as_ref()
            .and_then(|s| s.get("ui_scale"))
            .and_then(Value::as_str)
            .unwrap_or("standard")
    }

    pub fn first_warning(&self) -> Option<String> {
        self.state
            .as_ref()
            .and_then(|s| s.get("health_warnings"))
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(Value::as_str)
            .map(String::from)
    }
}

static NEXT_CB: AtomicU64 = AtomicU64::new(1);

type FetchCallback = Box<dyn FnOnce(AppData)>;
type RpcCallback = Box<dyn FnOnce(Value)>;

thread_local! {
    static FETCH_CBS: RefCell<HashMap<u64, FetchCallback>> = RefCell::new(HashMap::new());
    static RPC_CBS: RefCell<HashMap<u64, RpcCallback>> = RefCell::new(HashMap::new());
}

/// Fetches a full bundle of daemon state on a background thread and invokes `on_done` on the GTK main loop.
pub fn fetch_all_async<F>(socket: PathBuf, include_meta: bool, on_done: F)
where
    F: FnOnce(AppData) + 'static,
{
    let id = NEXT_CB.fetch_add(1, Ordering::Relaxed);
    FETCH_CBS.with(|m| m.borrow_mut().insert(id, Box::new(on_done)));
    thread::spawn(move || {
        let mut data = AppData::default();
        let st = ipc::dispatch(&socket, "get_state", &[]);
        if st.get("status").and_then(Value::as_str) == Some("state") {
            data.state = st.get("data").cloned();
        } else {
            data.error = st
                .get("message")
                .and_then(Value::as_str)
                .map(String::from)
                .or_else(|| Some("Cannot connect to dualfluxd".into()));
            glib::MainContext::default().invoke(move || {
                if let Some(cb) = FETCH_CBS.with(|m| m.borrow_mut().remove(&id)) {
                    cb(data);
                }
            });
            return;
        }

        let prof = ipc::dispatch(&socket, "profile_get", &[]);
        if prof.get("status").and_then(Value::as_str) == Some("ok") {
            data.profile = prof.get("data").cloned();
        }

        let poll = ipc::dispatch(&socket, "poll_info", &[]);
        if poll.get("status").and_then(Value::as_str) == Some("ok") {
            data.poll_info = poll.get("data").cloned();
        }

        if include_meta {
            let plist = ipc::dispatch(&socket, "profile_list", &[]);
            if let Some(arr) = plist.get("profiles").and_then(Value::as_array) {
                for item in arr {
                    if let (Some(id), Some(name)) = (
                        item.get("id").and_then(Value::as_str),
                        item.get("name").and_then(Value::as_str),
                    ) {
                        let is_global = item
                            .get("is_global")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        data.profiles
                            .push((id.to_string(), name.to_string(), is_global));
                    }
                }
            }
            let set = ipc::dispatch(&socket, "get_app_settings", &[]);
            if set.get("status").and_then(Value::as_str) == Some("ok") {
                data.settings = set.get("data").cloned();
            }
        }

        glib::MainContext::default().invoke(move || {
            if let Some(cb) = FETCH_CBS.with(|m| m.borrow_mut().remove(&id)) {
                cb(data);
            }
        });
    });
}

/// Runs a single IPC RPC on a worker thread and invokes `on_done` on the GTK main loop.
pub fn call_rpc_async<F>(socket: PathBuf, method: &'static str, args: Vec<Value>, on_done: F)
where
    F: FnOnce(Value) + 'static,
{
    let id = NEXT_CB.fetch_add(1, Ordering::Relaxed);
    RPC_CBS.with(|m| m.borrow_mut().insert(id, Box::new(on_done)));
    thread::spawn(move || {
        let reply = ipc::dispatch(&socket, method, &args);
        glib::MainContext::default().invoke(move || {
            if let Some(cb) = RPC_CBS.with(|m| m.borrow_mut().remove(&id)) {
                cb(reply);
            }
        });
    });
}
