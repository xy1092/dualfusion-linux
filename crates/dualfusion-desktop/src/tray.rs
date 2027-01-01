use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ksni::blocking::TrayMethods;
use ksni::menu::{CheckmarkItem, MenuItem, StandardItem, SubMenu};
use ksni::{Icon, ToolTip, Tray};
use serde_json::{Value, json};

use crate::TrayCmd;
use dualfusion_desktop::ipc;
use dualfusion_desktop::prefs::{DesktopPrefs, FlyoutAnchor};

#[derive(Clone, Debug, Default)]
pub struct TraySnapshot {
    pub online: bool,
    pub model: String,
    pub transport: String,
    pub battery_pct: Option<u64>,
    pub charging: bool,
    pub hz: u64,
    pub mode: String,
    pub hide_physical: bool,
    pub a2h: bool,
    pub muted: bool,
    pub oc_enabled: bool,
    pub oc_available: bool,
    pub profile_id: String,
    pub trigger_kind: String,
}

impl TraySnapshot {
    pub fn fetch(socket: &Path) -> Self {
        let mut s = Self::default();
        let state = ipc::dispatch(socket, "get_state", &[]);
        let Some(data) = state.get("data") else {
            return s;
        };
        let model = data.get("model").and_then(Value::as_str).unwrap_or("none");
        s.online = model != "none";
        s.model = match model {
            "dualsense_edge" => "DualSense Edge".into(),
            "dualsense" => "DualSense".into(),
            _ => "未连接手柄".into(),
        };
        s.transport = match data.get("transport").and_then(Value::as_str) {
            Some("usb") => "USB".into(),
            Some("bluetooth") => "BT".into(),
            _ => String::new(),
        };
        s.battery_pct = data.pointer("/battery/percent").and_then(Value::as_u64);
        s.charging = data
            .pointer("/battery/charging")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        s.hz = data
            .pointer("/polling/hz")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        s.mode = data
            .get("effective_mode")
            .and_then(Value::as_str)
            .unwrap_or("direct")
            .into();
        s.hide_physical = data
            .get("hide_physical")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        s.a2h = data
            .pointer("/audio_to_haptics/enabled")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        s.muted = data.get("muted").and_then(Value::as_bool).unwrap_or(false);
        s.profile_id = data
            .get("editing_profile_id")
            .or_else(|| data.get("active_profile_id"))
            .and_then(Value::as_str)
            .unwrap_or("global")
            .into();
        s.oc_enabled = data
            .pointer("/poll_info/active_module_jspoll")
            .and_then(Value::as_u64)
            == Some(1);
        s.oc_available = data
            .pointer("/poll_info/can_toggle")
            .and_then(Value::as_bool)
            .unwrap_or(false);

        let prof = ipc::dispatch(socket, "profile_get", &[]);
        if let Some(left) = prof.pointer("/data/adaptive_triggers/left") {
            s.trigger_kind = if left.as_str() == Some("Off") {
                "Off".into()
            } else if let Some(obj) = left.as_object() {
                obj.keys().next().cloned().unwrap_or_else(|| "Off".into())
            } else {
                "Off".into()
            };
        }
        s
    }

    fn summary(&self) -> String {
        if !self.online {
            return "DualFusion · 等待连接手柄".into();
        }
        let batt = self
            .battery_pct
            .map(|p| format!("{p}%{}", if self.charging { "⚡" } else { "" }))
            .unwrap_or_else(|| "—".into());
        format!(
            "{} · {} · {} {}Hz · {}",
            self.model,
            batt,
            self.transport,
            self.hz,
            mode_label(&self.mode)
        )
    }
}

fn mode_label(mode: &str) -> &'static str {
    match mode {
        "direct" => "原生直连",
        "virtual_ds5" => "虚拟 DS5",
        "xbox360" => "Xbox 360",
        "ds4" => "DS4",
        "keyboard" => "键鼠模式",
        _ => "直连",
    }
}

/// Programmatic 32x32 ARGB32 Emblem #5 (`双轨磁吸环抱 · Magnetic Dual-Arcs`) tray icon.
/// Upper brushed-titanium silver arc + lower desaturated protocol mist arc + fusion center dot.
fn magnetic_arcs_icon(online: bool, mode: &str) -> Icon {
    const W: i32 = 32;
    const H: i32 = 32;
    let mut data = vec![0u8; (W * H * 4) as usize];
    let (mr, mg, mb) = if !online {
        (0x7B_u8, 0x89_u8, 0x9E_u8)
    } else {
        match mode {
            "xbox360" => (0x79, 0xC9, 0x9B),
            "direct" => (0x73, 0xC6, 0xCC),
            "virtual_ds5" => (0x8E, 0xA9, 0xF0),
            "keyboard" => (0xD9, 0xA6, 0x6C),
            "ds4" => (0xD6, 0x82, 0x98),
            _ => (0x73, 0xC6, 0xCC),
        }
    };
    let rot = 35.0_f32.to_radians();
    let (sr, cr) = (rot.sin(), rot.cos());
    let cx = 15.5_f32;
    let cy = 15.5_f32;
    let r_mid = 10.6_f32;
    let half_w = 1.95_f32;

    let blend_px = |buf: &mut [u8], x: i32, y: i32, cov: f32, r: u8, g: u8, b: u8| {
        let a = (cov.clamp(0.0, 1.0) * 255.0).round() as u8;
        if a == 0 || !(0..W).contains(&x) || !(0..H).contains(&y) {
            return;
        }
        let idx = ((y * W + x) * 4) as usize;
        if a > buf[idx] {
            buf[idx] = a;
            buf[idx + 1] = r;
            buf[idx + 2] = g;
            buf[idx + 3] = b;
        }
    };

    for y in 0..H {
        for x in 0..W {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();

            // Center fusion core: solid dot online, hollow ring offline
            if online {
                let cov = (3.4 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    blend_px(&mut data, x, y, cov, mr, mg, mb);
                }
            } else {
                let cov = (1.1 - (dist - 3.2).abs()).clamp(0.0, 1.0);
                if cov > 0.0 {
                    blend_px(&mut data, x, y, cov * 0.85, mr, mg, mb);
                }
            }

            // Rotate coordinates by +35 deg so upper/lower symmetric gaps align at -35 deg
            let rx = dx * cr - dy * sr;
            let ry = dx * sr + dy * cr;
            let ang = ry.atan2(rx); // -pi..pi
            let ring_cov = (half_w + 0.65 - (dist - r_mid).abs()).clamp(0.0, 1.0);
            if ring_cov > 0.0 {
                // Upper arc: angle in [-pi + 0.34, -0.34]
                if (-std::f32::consts::PI + 0.34..=-0.34).contains(&ang) {
                    let fade = if online { 0.94 } else { 0.68 };
                    blend_px(&mut data, x, y, ring_cov * fade, 0xD0, 0xDA, 0xE6);
                } else if (0.34..=std::f32::consts::PI - 0.34).contains(&ang) {
                    let fade = if online { 0.96 } else { 0.68 };
                    blend_px(&mut data, x, y, ring_cov * fade, mr, mg, mb);
                }
            }
        }
    }
    Icon {
        width: W,
        height: H,
        data,
    }
}

struct DualFusionTray {
    socket: PathBuf,
    tx: Sender<TrayCmd>,
    snap: Arc<Mutex<TraySnapshot>>,
    prefs: Arc<Mutex<DesktopPrefs>>,
}

impl DualFusionTray {
    fn refresh_now(&self) {
        let next = TraySnapshot::fetch(&self.socket);
        if let Ok(mut guard) = self.snap.lock() {
            *guard = next;
        }
        let _ = self.tx.send(TrayCmd::RefreshUi);
    }

    fn apply_mode(&self, mode: &str) {
        let _ = ipc::dispatch(&self.socket, "set_mode", &[json!(mode), json!("auto")]);
        if mode != "direct" {
            let _ = ipc::dispatch(&self.socket, "set_hide_physical", &[json!(true)]);
        }
        self.refresh_now();
    }

    fn apply_trigger(&self, kind: &str) {
        let effect = match kind {
            "Feedback" => json!({"Feedback": {"start_pos": 48, "force": 120}}),
            "Weapon" => json!({"Weapon": {"start_pos": 2, "end_pos": 6, "force": 5}}),
            "Bow" => json!({"Bow": {"start_zone": 2, "end_zone": 6, "force": 6, "snap": 5}}),
            _ => json!("Off"),
        };
        let patch = json!({
            "adaptive_triggers": { "sync": true, "left": effect, "right": effect },
            "override_native_triggers": kind != "Off",
        });
        let pid = self
            .snap
            .lock()
            .map(|s| s.profile_id.clone())
            .unwrap_or_else(|_| "global".into());
        let _ = ipc::dispatch(&self.socket, "profile_patch", &[patch, json!(pid)]);
        self.refresh_now();
    }
}

impl Tray for DualFusionTray {
    fn id(&self) -> String {
        "dualfusion-desktop".into()
    }

    fn title(&self) -> String {
        "DualFusion".into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        let (online, mode) = self
            .snap
            .lock()
            .map(|s| (s.online, s.mode.clone()))
            .unwrap_or((false, "direct".into()));
        vec![magnetic_arcs_icon(online, &mode)]
    }

    fn tool_tip(&self) -> ToolTip {
        let desc = self
            .snap
            .lock()
            .map(|s| s.summary())
            .unwrap_or_else(|_| "DualFusion".into());
        ToolTip {
            title: "DualFusion".into(),
            description: desc,
            ..Default::default()
        }
    }

    fn activate(&mut self, x: i32, y: i32) {
        let _ = self.tx.send(TrayCmd::ToggleAt(x, y));
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let s = self.snap.lock().map(|g| g.clone()).unwrap_or_default();

        let modes_menu: Vec<MenuItem<Self>> = [
            ("direct", "原生直连 (Direct)"),
            ("virtual_ds5", "虚拟 DS5"),
            ("xbox360", "Xbox 360"),
            ("ds4", "DualShock 4"),
            ("keyboard", "键鼠模式"),
        ]
        .into_iter()
        .map(|(code, label)| {
            let code_owned = code.to_string();
            MenuItem::Checkmark(CheckmarkItem {
                label: label.into(),
                checked: s.mode == code,
                activate: Box::new(move |this: &mut Self| this.apply_mode(&code_owned)),
                ..Default::default()
            })
        })
        .collect();

        let triggers_menu: Vec<MenuItem<Self>> = [
            ("Off", "关闭"),
            ("Feedback", "轻阻尼"),
            ("Weapon", "步枪墙"),
            ("Bow", "弓弦回弹"),
        ]
        .into_iter()
        .map(|(code, label)| {
            let code_owned = code.to_string();
            MenuItem::Checkmark(CheckmarkItem {
                label: label.into(),
                checked: s.trigger_kind == code,
                activate: Box::new(move |this: &mut Self| this.apply_trigger(&code_owned)),
                ..Default::default()
            })
        })
        .collect();

        let cur_anchor = self
            .prefs
            .lock()
            .map(|p| p.anchor)
            .unwrap_or(FlyoutAnchor::Auto);
        let anchor_menu: Vec<MenuItem<Self>> = [
            (FlyoutAnchor::Auto, "跟随托盘图标（自动）"),
            (FlyoutAnchor::TopRight, "右上角（顶栏旁）"),
            (FlyoutAnchor::BottomRight, "右下角（任务栏旁）"),
            (FlyoutAnchor::TopLeft, "左上角"),
            (FlyoutAnchor::BottomLeft, "左下角"),
            (FlyoutAnchor::TopCenter, "顶部居中"),
            (FlyoutAnchor::BottomCenter, "底部居中"),
            (FlyoutAnchor::Center, "屏幕居中"),
        ]
        .into_iter()
        .map(|(a, label)| {
            MenuItem::Checkmark(CheckmarkItem {
                label: label.into(),
                checked: cur_anchor == a,
                activate: Box::new(move |this: &mut Self| {
                    let _ = this.tx.send(TrayCmd::SetAnchor(a));
                }),
                ..Default::default()
            })
        })
        .collect();

        vec![
            MenuItem::Standard(StandardItem {
                label: s.summary(),
                enabled: false,
                ..Default::default()
            }),
            MenuItem::Separator,
            MenuItem::Standard(StandardItem {
                label: "显示 / 隐藏状态浮窗".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCmd::ToggleWindow);
                }),
                ..Default::default()
            }),
            MenuItem::Standard(StandardItem {
                label: "◎ 打开轮盘 HUD".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCmd::OpenRadial);
                }),
                ..Default::default()
            }),
            MenuItem::Standard(StandardItem {
                label: "软件设置".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCmd::OpenPage("settings".into()));
                }),
                ..Default::default()
            }),
            MenuItem::SubMenu(SubMenu {
                label: "浮窗贴靠位置".into(),
                submenu: anchor_menu,
                ..Default::default()
            }),
            MenuItem::SubMenu(SubMenu {
                label: format!("输出模式 · {}", mode_label(&s.mode)),
                submenu: modes_menu,
                ..Default::default()
            }),
            MenuItem::SubMenu(SubMenu {
                label: "自适应扳机".into(),
                submenu: triggers_menu,
                ..Default::default()
            }),
            MenuItem::Separator,
            MenuItem::Checkmark(CheckmarkItem {
                label: "隐藏物理手柄 (防双输入)".into(),
                checked: s.hide_physical,
                activate: Box::new(move |this: &mut Self| {
                    let _ = ipc::dispatch(
                        &this.socket,
                        "set_hide_physical",
                        &[json!(!s.hide_physical)],
                    );
                    this.refresh_now();
                }),
                ..Default::default()
            }),
            MenuItem::Checkmark(CheckmarkItem {
                label: "桌面音频转触觉 (A2H)".into(),
                checked: s.a2h,
                activate: Box::new(move |this: &mut Self| {
                    let pid = this
                        .snap
                        .lock()
                        .map(|g| g.profile_id.clone())
                        .unwrap_or_else(|_| "global".into());
                    let _ = ipc::dispatch(
                        &this.socket,
                        "profile_patch",
                        &[json!({"audio_to_haptics": {"enabled": !s.a2h}}), json!(pid)],
                    );
                    this.refresh_now();
                }),
                ..Default::default()
            }),
            MenuItem::Checkmark(CheckmarkItem {
                label: "⚡ USB 1000Hz 超频".into(),
                checked: s.oc_enabled,
                enabled: s.oc_available,
                activate: Box::new(move |this: &mut Self| {
                    let _ = ipc::dispatch(&this.socket, "set_usb_polling", &[json!(!s.oc_enabled)]);
                    this.refresh_now();
                }),
                ..Default::default()
            }),
            MenuItem::Checkmark(CheckmarkItem {
                label: "硬件静音 · 橙灯".into(),
                checked: s.muted,
                activate: Box::new(move |this: &mut Self| {
                    let _ = ipc::dispatch(
                        &this.socket,
                        "set_mic_mute",
                        &[json!(!s.muted), json!("controller")],
                    );
                    this.refresh_now();
                }),
                ..Default::default()
            }),
            MenuItem::Separator,
            MenuItem::SubMenu(SubMenu {
                label: "脉冲自检".into(),
                submenu: vec![
                    MenuItem::Standard(StandardItem {
                        label: "双侧触觉脉冲".into(),
                        activate: Box::new(|this: &mut Self| {
                            let _ = ipc::dispatch(
                                &this.socket,
                                "trigger_test",
                                &[json!("haptics_both"), json!(600)],
                            );
                        }),
                        ..Default::default()
                    }),
                    MenuItem::Standard(StandardItem {
                        label: "扳机阻力脉冲".into(),
                        activate: Box::new(|this: &mut Self| {
                            let _ = ipc::dispatch(
                                &this.socket,
                                "trigger_test",
                                &[json!("triggers"), json!(600)],
                            );
                        }),
                        ..Default::default()
                    }),
                    MenuItem::Standard(StandardItem {
                        label: "扬声器测试音".into(),
                        activate: Box::new(|this: &mut Self| {
                            let _ = ipc::dispatch(&this.socket, "speaker_test", &[json!(600)]);
                        }),
                        ..Default::default()
                    }),
                ],
                ..Default::default()
            }),
            MenuItem::Separator,
            MenuItem::Standard(StandardItem {
                label: "退出 DualFusion".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCmd::Quit);
                }),
                ..Default::default()
            }),
        ]
    }
}

pub fn spawn_tray(socket: PathBuf, tx: Sender<TrayCmd>, prefs: Arc<Mutex<DesktopPrefs>>) -> bool {
    let snap = Arc::new(Mutex::new(TraySnapshot::fetch(&socket)));
    let tray = DualFusionTray {
        socket: socket.clone(),
        tx,
        snap: snap.clone(),
        prefs,
    };
    let handle = match tray.spawn() {
        Ok(h) => h,
        Err(err) => {
            eprintln!("dualfusion-desktop: StatusNotifierItem tray unavailable: {err}");
            return false;
        }
    };
    thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(2));
            let next = TraySnapshot::fetch(&socket);
            if let Ok(mut guard) = snap.lock() {
                *guard = next;
            }
            handle.update(|_| {});
        }
    });
    true
}
