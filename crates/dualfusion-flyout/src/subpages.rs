use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use dualfusion_desktop::prefs::{self, FlyoutAnchor};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, ApplicationWindow, Box as GtkBox, Button, Label, Orientation, Stack, StackTransitionType,
};
use serde_json::{Value, json};

use crate::draw::{
    PadTelemetry, StickCurveState, TriggerCurveState, build_controller_map, build_curve_graph,
    build_trigger_graph,
};
use crate::layer;
use crate::model::{AppData, call_rpc_async};
use crate::theme;
use crate::ui::{
    dropdown_row, group_box, scrolled_area, section_label, slider_row, subpage_header, switch_row,
};

const REMAP_BUTTONS: &[(usize, &str)] = &[
    (0, "D-Pad ↑"),
    (1, "D-Pad →"),
    (2, "D-Pad ↓"),
    (3, "D-Pad ←"),
    (4, "□ Square"),
    (5, "× Cross"),
    (6, "○ Circle"),
    (7, "△ Triangle"),
    (8, "L1"),
    (9, "R1"),
    (10, "L2 Click"),
    (11, "R2 Click"),
    (12, "Create"),
    (13, "Options"),
    (14, "L3"),
    (15, "R3"),
    (16, "PS / Guide"),
    (17, "Touchpad"),
    (18, "Mute"),
    (20, "Edge FnL"),
    (21, "Edge FnR"),
    (22, "Edge Left Paddle"),
    (23, "Edge Right Paddle"),
];

const CURVE_KEYS: &[(&str, &str, f64)] = &[
    ("Linear", "线性 (Linear)", 1.0),
    ("Precision", "精准 (Precision)", 1.7),
    ("Dynamic", "动态 (Dynamic)", 1.35),
    ("Aggressive", "灵敏 (Aggressive)", 0.7),
];

const TRIGGER_EFFECTS: &[(&str, &str)] = &[
    ("Off", "关闭"),
    ("Feedback", "固定阻力 (Feedback)"),
    ("Weapon", "扳机墙 (Weapon)"),
    ("Bow", "弓弦回弹 (Bow)"),
    ("SlopeFeedback", "渐进阻力 (Slope)"),
    ("Vibration", "马达震动 (Vibration)"),
];

const ANCHOR_ITEMS: &[(FlyoutAnchor, &str)] = &[
    (FlyoutAnchor::Auto, "跟随托盘图标（自动）"),
    (FlyoutAnchor::BottomRight, "右下角（任务栏旁）"),
    (FlyoutAnchor::TopRight, "右上角（顶栏旁）"),
    (FlyoutAnchor::BottomLeft, "左下角"),
    (FlyoutAnchor::TopLeft, "左上角"),
    (FlyoutAnchor::BottomCenter, "底部居中"),
    (FlyoutAnchor::TopCenter, "顶部居中"),
    (FlyoutAnchor::Center, "屏幕居中"),
];

const ACCENT_ITEMS: &[(&str, &str)] = &[
    ("champagne", "香槟金"),
    ("aurora", "极光青"),
    ("cobalt", "钴蓝"),
    ("orchid", "兰紫"),
    ("emerald", "翠绿"),
];

const LIGHT_PRESETS: &[(&str, &str)] = &[
    ("BatteryGradient", "电量渐变"),
    ("Blue", "静谧蓝"),
    ("Emerald", "翡翠绿"),
    ("Purple", "幻影紫"),
    ("Red", "烈焰红"),
    ("Off", "关闭"),
];

fn make_tab_shell(
    title: &str,
    subtitle: &str,
    tabs: &[(&str, &str, GtkBox)],
    on_back: Rc<dyn Fn()>,
    on_close: Rc<dyn Fn()>,
) -> GtkBox {
    let shell = GtkBox::new(Orientation::Vertical, 8);
    shell.add_css_class("df-subshell");
    shell.set_hexpand(true);
    shell.set_vexpand(true);

    let (head, back_btn, close_btn) = subpage_header(title, subtitle);
    back_btn.connect_clicked(move |_| on_back());
    close_btn.connect_clicked(move |_| on_close());
    shell.append(&head);

    let tabbar = GtkBox::new(Orientation::Horizontal, 4);
    tabbar.add_css_class("df-tabbar");

    let stack = Stack::new();
    stack.set_transition_type(StackTransitionType::Crossfade);
    stack.set_transition_duration(120);
    stack.set_vexpand(true);

    let btns: Rc<RefCell<Vec<(String, Button)>>> = Rc::new(RefCell::new(Vec::new()));
    for (idx, (id, label, content)) in tabs.iter().enumerate() {
        let b = Button::with_label(label);
        b.add_css_class("df-tab");
        if idx == 0 {
            b.add_css_class("df-tab-on");
        }
        let scrolled = scrolled_area(content);
        stack.add_named(&scrolled, Some(id));
        tabbar.append(&b);
        let id_str = (*id).to_string();
        btns.borrow_mut().push((id_str.clone(), b.clone()));

        let stack_c = stack.clone();
        let btns_c = btns.clone();
        b.connect_clicked(move |_| {
            stack_c.set_visible_child_name(&id_str);
            for (k, other) in btns_c.borrow().iter() {
                if k == &id_str {
                    other.add_css_class("df-tab-on");
                } else {
                    other.remove_css_class("df-tab-on");
                }
            }
        });
    }

    shell.append(&tabbar);
    shell.append(&stack);
    shell
}

/// Builds the `按键与摇杆配置` in-place subpage (Sticks & Gyro | Button Remap | Profiles).
pub fn build_controls_page(
    data: &AppData,
    socket: PathBuf,
    on_back: Rc<dyn Fn()>,
    on_close: Rc<dyn Fn()>,
    on_refresh: Rc<dyn Fn()>,
) -> GtkBox {
    let pid = data.profile_id();
    let prof = data.profile.clone().unwrap_or_else(|| json!({}));

    // Tab 1: Sticks, Gyro & Touchpad
    let axes_tab = GtkBox::new(Orientation::Vertical, 8);
    let curve_state = Rc::new(RefCell::new(StickCurveState {
        deadzone: prof
            .pointer("/left_stick/deadzone")
            .and_then(Value::as_f64)
            .unwrap_or(0.08),
        anti_deadzone: prof
            .pointer("/left_stick/anti_deadzone")
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
        outer_deadzone: prof
            .pointer("/left_stick/outer_deadzone")
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
        exponent: 1.0,
        accent: crate::model::mode_info(data.effective_mode()).rgb,
    }));
    let curve_area = build_curve_graph(curve_state.clone());

    axes_tab.append(&section_label("左摇杆曲线与死区"));
    let stick_grp = group_box();
    stick_grp.append(&curve_area);

    let cur_curve_idx = match prof.pointer("/left_stick/curve").and_then(Value::as_str) {
        Some("Precision") => 1,
        Some("Dynamic") => 2,
        Some("Aggressive") => 3,
        _ => 0,
    };
    let curve_labels: Vec<&str> = CURVE_KEYS.iter().map(|x| x.1).collect();
    let (curve_row, curve_dd) = dropdown_row("响应曲线", &curve_labels, cur_curve_idx);
    stick_grp.append(&curve_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        let cs = curve_state.clone();
        let ca = curve_area.clone();
        curve_dd.connect_selected_notify(move |dd| {
            let idx = dd.selected() as usize;
            if let Some((key, _, exp)) = CURVE_KEYS.get(idx) {
                cs.borrow_mut().exponent = *exp;
                ca.queue_draw();
                call_rpc_async(
                    sock.clone(),
                    "profile_patch",
                    vec![json!({"left_stick": {"curve": key}}), json!(pid_c)],
                    |_| {},
                );
            }
        });
    }

    let dz_pct = (curve_state.borrow().deadzone * 100.0).round();
    let (dz_row, dz_sc, dz_lbl) = slider_row(
        "内死区 (Deadzone)",
        0.0,
        35.0,
        1.0,
        dz_pct,
        &format!("{dz_pct:.0}%"),
    );
    stick_grp.append(&dz_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        let cs = curve_state.clone();
        let ca = curve_area.clone();
        dz_sc.connect_value_changed(move |sc| {
            let v = sc.value().round();
            dz_lbl.set_text(&format!("{v:.0}%"));
            cs.borrow_mut().deadzone = v / 100.0;
            ca.queue_draw();
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![json!({"left_stick": {"deadzone": v / 100.0}}), json!(pid_c)],
                |_| {},
            );
        });
    }

    let adz_pct = (curve_state.borrow().anti_deadzone * 100.0).round();
    let (adz_row, adz_sc, adz_lbl) = slider_row(
        "反死区补偿",
        0.0,
        35.0,
        1.0,
        adz_pct,
        &format!("{adz_pct:.0}%"),
    );
    stick_grp.append(&adz_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        let cs = curve_state.clone();
        let ca = curve_area.clone();
        adz_sc.connect_value_changed(move |sc| {
            let v = sc.value().round();
            adz_lbl.set_text(&format!("{v:.0}%"));
            cs.borrow_mut().anti_deadzone = v / 100.0;
            ca.queue_draw();
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![
                    json!({"left_stick": {"anti_deadzone": v / 100.0}}),
                    json!(pid_c),
                ],
                |_| {},
            );
        });
    }

    let r_dz_pct = (prof
        .pointer("/right_stick/deadzone")
        .and_then(Value::as_f64)
        .unwrap_or(0.08)
        * 100.0)
        .round();
    let (rdz_row, rdz_sc, rdz_lbl) = slider_row(
        "右摇杆内死区",
        0.0,
        35.0,
        1.0,
        r_dz_pct,
        &format!("{r_dz_pct:.0}%"),
    );
    stick_grp.append(&rdz_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        rdz_sc.connect_value_changed(move |sc| {
            let v = sc.value().round();
            rdz_lbl.set_text(&format!("{v:.0}%"));
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![
                    json!({"right_stick": {"deadzone": v / 100.0}}),
                    json!(pid_c),
                ],
                |_| {},
            );
        });
    }

    let swap_on = prof
        .get("swap_sticks")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let (swap_row, swap_sw) = switch_row("交换左右摇杆", None, swap_on);
    stick_grp.append(&swap_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        swap_sw.connect_state_set(move |_, active| {
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![json!({"swap_sticks": active}), json!(pid_c)],
                |_| {},
            );
            glib::Propagation::Proceed
        });
    }
    axes_tab.append(&stick_grp);

    // Gyro & Touchpad group
    axes_tab.append(&section_label("陀螺仪与触控板"));
    let gyro_grp = group_box();
    let gyro_modes = ["Off", "RightStick", "Mouse", "FlickStick"];
    let gyro_labels = ["关闭", "右摇杆模拟", "鼠标瞄准", "Flick Stick"];
    let g_idx = prof
        .pointer("/gyro/mode")
        .and_then(Value::as_str)
        .and_then(|s| gyro_modes.iter().position(|x| *x == s))
        .unwrap_or(0) as u32;
    let (gm_row, gm_dd) = dropdown_row("陀螺仪模式", &gyro_labels, g_idx);
    gyro_grp.append(&gm_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        gm_dd.connect_selected_notify(move |dd| {
            if let Some(m) = gyro_modes.get(dd.selected() as usize) {
                call_rpc_async(
                    sock.clone(),
                    "profile_patch",
                    vec![json!({"gyro": {"mode": m}}), json!(pid_c)],
                    |_| {},
                );
            }
        });
    }

    let g_sens = prof
        .pointer("/gyro/sensitivity")
        .and_then(Value::as_f64)
        .unwrap_or(1.0);
    let (gs_row, gs_sc, gs_lbl) = slider_row(
        "体感灵敏度",
        0.2,
        4.0,
        0.1,
        g_sens,
        &format!("{g_sens:.1}x"),
    );
    gyro_grp.append(&gs_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        gs_sc.connect_value_changed(move |sc| {
            let v = (sc.value() * 10.0).round() / 10.0;
            gs_lbl.set_text(&format!("{v:.1}x"));
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![json!({"gyro": {"sensitivity": v}}), json!(pid_c)],
                |_| {},
            );
        });
    }

    let tp_modes = ["Native", "Mouse", "DialScroll"];
    let tp_labels = ["原生触控板", "笔记本鼠标", "环绕转盘滚轮"];
    let tp_idx = prof
        .pointer("/touchpad/mode")
        .and_then(Value::as_str)
        .and_then(|s| tp_modes.iter().position(|x| *x == s))
        .unwrap_or(0) as u32;
    let (tp_row, tp_dd) = dropdown_row("触控板模式", &tp_labels, tp_idx);
    gyro_grp.append(&tp_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        tp_dd.connect_selected_notify(move |dd| {
            if let Some(m) = tp_modes.get(dd.selected() as usize) {
                call_rpc_async(
                    sock.clone(),
                    "profile_patch",
                    vec![json!({"touchpad": {"mode": m}}), json!(pid_c)],
                    |_| {},
                );
            }
        });
    }

    let gyro_btns = GtkBox::new(Orientation::Horizontal, 8);
    gyro_btns.set_homogeneous(true);
    let cal_btn = Button::with_label("校准陀螺仪");
    cal_btn.add_css_class("df-btn");
    let desk_btn = Button::with_label("一键桌面键鼠预设");
    desk_btn.add_css_class("df-btn");
    gyro_btns.append(&cal_btn);
    gyro_btns.append(&desk_btn);
    gyro_grp.append(&gyro_btns);
    {
        let sock = socket.clone();
        cal_btn.connect_clicked(move |_| {
            call_rpc_async(sock.clone(), "calibrate_gyro", vec![json!(false)], |_| {});
        });
    }
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        let r = on_refresh.clone();
        desk_btn.connect_clicked(move |_| {
            let r2 = r.clone();
            call_rpc_async(
                sock.clone(),
                "profile_apply_desktop_preset",
                vec![json!(pid_c)],
                move |_| r2(),
            );
        });
    }
    axes_tab.append(&gyro_grp);

    // Tab 2: Button Remapping
    let remap_tab = GtkBox::new(Orientation::Vertical, 8);
    let remap_grp = group_box();
    let guide_keys = ["Auto", "Native", "Disabled"];
    let guide_labels = ["自动", "原生透传", "禁用"];
    let guide_idx = prof
        .get("guide_method")
        .and_then(Value::as_str)
        .and_then(|s| guide_keys.iter().position(|x| *x == s))
        .unwrap_or(0) as u32;
    let (gd_row, gd_dd) = dropdown_row("PS / Guide 键", &guide_labels, guide_idx);
    remap_grp.append(&gd_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        gd_dd.connect_selected_notify(move |dd| {
            if let Some(m) = guide_keys.get(dd.selected() as usize) {
                call_rpc_async(
                    sock.clone(),
                    "profile_patch",
                    vec![json!({"guide_method": m}), json!(pid_c)],
                    |_| {},
                );
            }
        });
    }

    let bindings_state: Rc<RefCell<Vec<Value>>> = Rc::new(RefCell::new(
        prof.pointer("/button_map/bindings")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
    ));

    let clear_btn = Button::with_label("清空全部按键重映射");
    clear_btn.add_css_class("df-btn");
    clear_btn.add_css_class("df-danger");
    remap_grp.append(&clear_btn);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        let r = on_refresh.clone();
        clear_btn.connect_clicked(move |_| {
            let cleared: Vec<Value> = (0..26).map(|_| json!({"base": null})).collect();
            let r2 = r.clone();
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![json!({"button_map": {"bindings": cleared}}), json!(pid_c)],
                move |_| r2(),
            );
        });
    }

    let mut target_labels: Vec<&str> = vec!["默认"];
    target_labels.extend(REMAP_BUTTONS.iter().map(|x| x.1));
    for &(btn_idx, btn_name) in REMAP_BUTTONS {
        let cur_base = bindings_state
            .borrow()
            .get(btn_idx)
            .and_then(|b| b.get("base"))
            .and_then(Value::as_u64)
            .map(|v| v as usize);
        let sel = cur_base
            .and_then(|target| REMAP_BUTTONS.iter().position(|(i, _)| *i == target))
            .map(|p| (p + 1) as u32)
            .unwrap_or(0);
        let (row, dd) = dropdown_row(btn_name, &target_labels, sel);
        remap_grp.append(&row);

        let sock = socket.clone();
        let pid_c = pid.clone();
        let bs = bindings_state.clone();
        dd.connect_selected_notify(move |dd| {
            let pos = dd.selected() as usize;
            let next_base = if pos == 0 {
                Value::Null
            } else {
                REMAP_BUTTONS
                    .get(pos - 1)
                    .map(|(i, _)| json!(*i))
                    .unwrap_or(Value::Null)
            };
            let mut copy = bs.borrow_mut();
            if copy.len() < 26 {
                copy.resize(26, json!({"base": null}));
            }
            if let Some(obj) = copy[btn_idx].as_object_mut() {
                obj.insert("base".into(), next_base);
            } else {
                copy[btn_idx] = json!({"base": next_base});
            }
            let payload = copy.clone();
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![json!({"button_map": {"bindings": payload}}), json!(pid_c)],
                |_| {},
            );
        });
    }
    remap_tab.append(&remap_grp);

    // Tab 3: Profiles
    let prof_tab = GtkBox::new(Orientation::Vertical, 8);
    prof_tab.append(&section_label("当前游戏方案"));
    let p_grp = group_box();
    let p_labels_owned: Vec<String> = if data.profiles.is_empty() {
        vec!["全局默认".into()]
    } else {
        data.profiles
            .iter()
            .map(|(_, n, _)| {
                if n == "Global" {
                    "全局默认".into()
                } else {
                    n.clone()
                }
            })
            .collect()
    };
    let p_refs: Vec<&str> = p_labels_owned.iter().map(String::as_str).collect();
    let cur_p_idx = data
        .profiles
        .iter()
        .position(|(id, _, _)| *id == pid)
        .unwrap_or(0) as u32;
    let (prow, pdd) = dropdown_row("选择方案", &p_refs, cur_p_idx);
    p_grp.append(&prow);
    {
        let ids: Vec<String> = data.profiles.iter().map(|(id, _, _)| id.clone()).collect();
        let sock = socket.clone();
        let r = on_refresh.clone();
        pdd.connect_selected_notify(move |dd| {
            if let Some(id) = ids.get(dd.selected() as usize) {
                let r2 = r.clone();
                call_rpc_async(sock.clone(), "profile_select", vec![json!(id)], move |_| {
                    r2();
                });
            }
        });
    }

    let fg = data
        .state
        .as_ref()
        .and_then(|s| {
            s.pointer("/foreground/title")
                .or_else(|| s.pointer("/foreground/app_id"))
        })
        .and_then(Value::as_str)
        .unwrap_or("无前台游戏");
    let fg_row = GtkBox::new(Orientation::Horizontal, 8);
    let fg_l = Label::new(Some("当前前台应用"));
    fg_l.set_hexpand(true);
    fg_l.set_halign(Align::Start);
    let fg_r = Label::new(Some(fg));
    fg_r.add_css_class("df-muted");
    fg_row.append(&fg_l);
    fg_row.append(&fg_r);
    p_grp.append(&fg_row);

    let p_btns = GtkBox::new(Orientation::Horizontal, 6);
    p_btns.set_homogeneous(true);
    let bind_btn = Button::with_label("绑定前台");
    bind_btn.add_css_class("df-btn");
    bind_btn.add_css_class("df-primary");
    let reset_btn = Button::with_label("重置");
    reset_btn.add_css_class("df-btn");
    let del_btn = Button::with_label("删除");
    del_btn.add_css_class("df-btn");
    del_btn.add_css_class("df-danger");
    del_btn.set_sensitive(pid != "global");
    p_btns.append(&bind_btn);
    p_btns.append(&reset_btn);
    p_btns.append(&del_btn);
    p_grp.append(&p_btns);
    {
        let sock = socket.clone();
        let fg_name = fg.to_string();
        let r = on_refresh.clone();
        bind_btn.connect_clicked(move |_| {
            let r2 = r.clone();
            call_rpc_async(
                sock.clone(),
                "profile_save_for_foreground",
                vec![json!(fg_name)],
                move |_| r2(),
            );
        });
    }
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        let r = on_refresh.clone();
        reset_btn.connect_clicked(move |_| {
            let r2 = r.clone();
            call_rpc_async(
                sock.clone(),
                "profile_reset",
                vec![json!(pid_c)],
                move |_| {
                    r2();
                },
            );
        });
    }
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        let r = on_refresh.clone();
        del_btn.connect_clicked(move |_| {
            let r2 = r.clone();
            call_rpc_async(
                sock.clone(),
                "profile_delete",
                vec![json!(pid_c)],
                move |_| {
                    r2();
                },
            );
        });
    }
    prof_tab.append(&p_grp);

    make_tab_shell(
        "按键与摇杆配置",
        "摇杆曲线、陀螺仪、触控板、映射与方案",
        &[
            ("axes", "摇杆与体感", axes_tab),
            ("remap", "按键映射", remap_tab),
            ("profiles", "游戏方案", prof_tab),
        ],
        on_back,
        on_close,
    )
}

#[derive(Clone, Debug)]
struct TrigParams {
    kind: String,
    start: f64,
    end: f64,
    force: f64,
    end_force: f64,
    snap: f64,
    freq_hz: f64,
}

impl Default for TrigParams {
    fn default() -> Self {
        Self {
            kind: "Off".into(),
            start: 2.0,
            end: 6.0,
            force: 5.0,
            end_force: 7.0,
            snap: 5.0,
            freq_hz: 24.0,
        }
    }
}

fn parse_trig_params(val: Option<&Value>) -> TrigParams {
    let mut p = TrigParams::default();
    let Some(v) = val else {
        return p;
    };
    if v.as_str() == Some("Off") {
        p.kind = "Off".into();
        return p;
    }
    let Some(obj) = v.as_object() else {
        return p;
    };
    if let Some(fb) = obj.get("Feedback") {
        p.kind = "Feedback".into();
        let pos = fb.get("start_pos").and_then(Value::as_u64).unwrap_or(50);
        let frc = fb.get("force").and_then(Value::as_u64).unwrap_or(160);
        p.start = ((pos * 9 + 112) / 224).min(9) as f64;
        p.force = ((frc * 8 + 127) / 255).clamp(1, 8) as f64;
    } else if let Some(wp) = obj.get("Weapon") {
        p.kind = "Weapon".into();
        let s = wp
            .get("start_pos")
            .and_then(Value::as_u64)
            .unwrap_or(2)
            .clamp(2, 7);
        let e = wp
            .get("end_pos")
            .and_then(Value::as_u64)
            .unwrap_or(6)
            .clamp(s + 1, 8);
        let f = wp.get("force").and_then(Value::as_u64).unwrap_or(4);
        p.start = s as f64;
        p.end = e as f64;
        p.force = (f + 1).clamp(1, 8) as f64;
    } else if let Some(bw) = obj.get("Bow") {
        p.kind = "Bow".into();
        let s = bw
            .get("start_zone")
            .and_then(Value::as_u64)
            .unwrap_or(2)
            .min(6);
        let e = bw
            .get("end_zone")
            .and_then(Value::as_u64)
            .unwrap_or(6)
            .clamp(s + 1, 8);
        let f = bw.get("force").and_then(Value::as_u64).unwrap_or(4);
        let sn = bw.get("snap").and_then(Value::as_u64).unwrap_or(4);
        p.start = s as f64;
        p.end = e as f64;
        p.force = (f + 1).clamp(1, 8) as f64;
        p.snap = (sn + 1).clamp(1, 8) as f64;
    } else if let Some(sl) = obj.get("SlopeFeedback") {
        p.kind = "SlopeFeedback".into();
        let s = sl
            .get("start_pos")
            .and_then(Value::as_u64)
            .unwrap_or(1)
            .min(8);
        let e = sl
            .get("end_pos")
            .and_then(Value::as_u64)
            .unwrap_or(8)
            .clamp(s + 1, 9);
        let sf = sl.get("start_force").and_then(Value::as_u64).unwrap_or(2);
        let ef = sl.get("end_force").and_then(Value::as_u64).unwrap_or(7);
        p.start = s as f64;
        p.end = e as f64;
        p.force = sf.clamp(1, 8) as f64;
        p.end_force = ef.clamp(1, 8) as f64;
    } else if let Some(vb) = obj.get("Vibration") {
        p.kind = "Vibration".into();
        let pos = vb.get("start_pos").and_then(Value::as_u64).unwrap_or(50);
        let amp = vb.get("amplitude").and_then(Value::as_u64).unwrap_or(160);
        let hz = vb.get("frequency_hz").and_then(Value::as_u64).unwrap_or(24);
        p.start = ((pos * 9 + 112) / 224).min(9) as f64;
        p.force = ((amp * 8 + 127) / 255).clamp(1, 8) as f64;
        p.freq_hz = hz.clamp(5, 60) as f64;
    }
    p
}

fn encode_trig_json(p: &TrigParams) -> Value {
    match p.kind.as_str() {
        "Feedback" => {
            let start_u8 = ((p.start.round() as u64).min(9) * 224) / 9;
            let force_u8 = (((p.force.round() as u64).clamp(1, 8) * 255) / 8).clamp(31, 255);
            json!({"Feedback": {"start_pos": start_u8, "force": force_u8}})
        }
        "Weapon" => {
            let ws = (p.start.round() as u64).clamp(2, 7);
            let we = (p.end.round() as u64).clamp(ws + 1, 8);
            let pf = (p.force.round() as u64).clamp(1, 8) - 1;
            json!({"Weapon": {"start_pos": ws, "end_pos": we, "force": pf}})
        }
        "Bow" => {
            let bs = (p.start.round() as u64).min(6);
            let be = (p.end.round() as u64).clamp(bs + 1, 8);
            let pf = (p.force.round() as u64).clamp(1, 8) - 1;
            let sn = (p.snap.round() as u64).clamp(1, 8) - 1;
            json!({"Bow": {"start_zone": bs, "end_zone": be, "force": pf, "snap": sn}})
        }
        "SlopeFeedback" => {
            let ss = (p.start.round() as u64).min(8);
            let se = (p.end.round() as u64).clamp(ss + 1, 9);
            let sf = (p.force.round() as u64).clamp(1, 8);
            let ef = (p.end_force.round() as u64).clamp(1, 8);
            json!({"SlopeFeedback": {"start_pos": ss, "end_pos": se, "start_force": sf, "end_force": ef}})
        }
        "Vibration" => {
            let start_u8 = ((p.start.round() as u64).min(9) * 224) / 9;
            let amp_u8 = (((p.force.round() as u64).clamp(1, 8) * 255) / 8).clamp(31, 255);
            let hz = (p.freq_hz.round() as u64).clamp(5, 60);
            json!({"Vibration": {"start_pos": start_u8, "amplitude": amp_u8, "frequency_hz": hz}})
        }
        _ => json!("Off"),
    }
}

fn make_single_shell(
    title: &str,
    subtitle: &str,
    body: GtkBox,
    on_back: Rc<dyn Fn()>,
    on_close: Rc<dyn Fn()>,
) -> GtkBox {
    let shell = GtkBox::new(Orientation::Vertical, 8);
    shell.add_css_class("df-subshell");
    shell.set_hexpand(true);
    shell.set_vexpand(true);

    let (hdr, back, close) = subpage_header(title, subtitle);
    back.connect_clicked(move |_| on_back());
    close.connect_clicked(move |_| on_close());
    shell.append(&hdr);
    shell.append(&scrolled_area(&body));
    shell
}

/// Builds a strict 1-to-1 dedicated Feel subpage (`"trig"`, `"a2h"`, or `"led"`)
/// or falls back to the tabbed `build_feel_page` shell.
pub fn build_feel_section_page(
    section: &str,
    data: &AppData,
    socket: PathBuf,
    on_back: Rc<dyn Fn()>,
    on_close: Rc<dyn Fn()>,
    on_refresh: Rc<dyn Fn()>,
) -> GtkBox {
    build_feel_impl(Some(section), data, socket, on_back, on_close, on_refresh)
}

/// Builds the `高级手感` in-place subpage (Triggers | Audio & A2H | Lightbar & Persona).
pub fn build_feel_page(
    data: &AppData,
    socket: PathBuf,
    on_back: Rc<dyn Fn()>,
    on_close: Rc<dyn Fn()>,
    on_refresh: Rc<dyn Fn()>,
) -> GtkBox {
    build_feel_impl(None, data, socket, on_back, on_close, on_refresh)
}

fn build_feel_impl(
    single_section: Option<&str>,
    data: &AppData,
    socket: PathBuf,
    on_back: Rc<dyn Fn()>,
    on_close: Rc<dyn Fn()>,
    on_refresh: Rc<dyn Fn()>,
) -> GtkBox {
    let pid = data.profile_id();
    let prof = data.profile.clone().unwrap_or_else(|| json!({}));

    // Tab 1: Adaptive Triggers (with live Cairo curve + full per-mode controls + L2/R2 sync)
    let trig_tab = GtkBox::new(Orientation::Vertical, 8);
    trig_tab.append(&section_label("自适应扳机效果"));
    let t_grp = group_box();

    let init_sync = prof
        .pointer("/adaptive_triggers/sync")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let left_params = Rc::new(RefCell::new(parse_trig_params(
        prof.pointer("/adaptive_triggers/left"),
    )));
    let right_params = Rc::new(RefCell::new(parse_trig_params(
        prof.pointer("/adaptive_triggers/right"),
    )));
    // 0 = L2+R2 同步, 1 = 单独 L2, 2 = 单独 R2
    let edit_side = Rc::new(Cell::new(if init_sync { 0u8 } else { 1u8 }));

    let side_bar = GtkBox::new(Orientation::Horizontal, 4);
    side_bar.set_homogeneous(true);
    let btn_sync = Button::with_label("L2 + R2 同步");
    let btn_l2 = Button::with_label("单独 L2");
    let btn_r2 = Button::with_label("单独 R2");
    for (idx, b) in [(&btn_sync), (&btn_l2), (&btn_r2)].into_iter().enumerate() {
        b.add_css_class("df-btn");
        if edit_side.get() == idx as u8 {
            b.add_css_class("df-active");
        }
        side_bar.append(b);
    }
    t_grp.append(&side_bar);

    let init_active = left_params.borrow().clone();
    let trig_curve_state = Rc::new(RefCell::new(TriggerCurveState {
        mode: init_active.kind.clone(),
        start: init_active.start,
        end: init_active.end,
        force: init_active.force,
        end_force: init_active.end_force,
        snap: init_active.snap,
        freq_hz: init_active.freq_hz,
        side_label: if init_sync { "L2 + R2" } else { "L2" }.into(),
        accent: crate::model::mode_info(data.effective_mode()).rgb,
    }));
    let trig_graph = build_trigger_graph(trig_curve_state.clone());
    t_grp.append(&trig_graph);

    let t_idx = TRIGGER_EFFECTS
        .iter()
        .position(|(k, _)| *k == init_active.kind)
        .unwrap_or(0) as u32;
    let t_labels: Vec<&str> = TRIGGER_EFFECTS.iter().map(|x| x.1).collect();
    let (eff_row, eff_dd) = dropdown_row("阻力模式", &t_labels, t_idx);
    t_grp.append(&eff_row);

    // Per-mode dynamic sliders (all linear wheel-stepped via `slider_row` -> `make_linear_scale`)
    let (start_row, start_sc, start_lbl) =
        slider_row("起始位置", 0.0, 9.0, 1.0, init_active.start, "2 / 9");
    let start_title_lbl = start_row
        .first_child()
        .and_then(|h| h.first_child())
        .and_then(|w| w.downcast::<Label>().ok())
        .expect("slider title label");
    t_grp.append(&start_row);

    let (end_row, end_sc, end_lbl) =
        slider_row("结束位置", 1.0, 9.0, 1.0, init_active.end, "6 / 9");
    let end_title_lbl = end_row
        .first_child()
        .and_then(|h| h.first_child())
        .and_then(|w| w.downcast::<Label>().ok())
        .expect("slider title label");
    t_grp.append(&end_row);

    let (force_row, force_sc, force_lbl) =
        slider_row("阻力强度", 1.0, 8.0, 1.0, init_active.force, "5 / 8");
    let force_title_lbl = force_row
        .first_child()
        .and_then(|h| h.first_child())
        .and_then(|w| w.downcast::<Label>().ok())
        .expect("slider title label");
    t_grp.append(&force_row);

    let (end_force_row, end_force_sc, end_force_lbl) =
        slider_row("末端阻力", 1.0, 8.0, 1.0, init_active.end_force, "7 / 8");
    t_grp.append(&end_force_row);

    let (snap_row, snap_sc, snap_lbl) =
        slider_row("释放回弹力", 1.0, 8.0, 1.0, init_active.snap, "5 / 8");
    t_grp.append(&snap_row);

    let (freq_row, freq_sc, freq_lbl) =
        slider_row("震动频率", 5.0, 60.0, 1.0, init_active.freq_hz, "24 Hz");
    t_grp.append(&freq_row);

    let syncing_trig = Rc::new(Cell::new(false));
    let trig_seq = Rc::new(Cell::new(0u64));

    // Helper: update slider ranges, labels, visibility & Cairo curve from active TrigParams
    let refresh_trig_ui: Rc<dyn Fn()> = {
        let lp = left_params.clone();
        let rp = right_params.clone();
        let side = edit_side.clone();
        let syncing = syncing_trig.clone();
        let curve = trig_curve_state.clone();
        let graph = trig_graph.clone();
        let dd = eff_dd.clone();
        let s_row = start_row.clone();
        let s_sc = start_sc.clone();
        let s_lbl = start_lbl.clone();
        let s_title = start_title_lbl.clone();
        let e_row = end_row.clone();
        let e_sc = end_sc.clone();
        let e_lbl = end_lbl.clone();
        let e_title = end_title_lbl.clone();
        let f_row = force_row.clone();
        let f_sc = force_sc.clone();
        let f_lbl = force_lbl.clone();
        let f_title = force_title_lbl.clone();
        let ef_row = end_force_row.clone();
        let ef_sc = end_force_sc.clone();
        let ef_lbl = end_force_lbl.clone();
        let sn_row = snap_row.clone();
        let sn_sc = snap_sc.clone();
        let sn_lbl = snap_lbl.clone();
        let fq_row = freq_row.clone();
        let fq_sc = freq_sc.clone();
        let fq_lbl = freq_lbl.clone();
        Rc::new(move || {
            syncing.set(true);
            let p = if side.get() == 2 {
                rp.borrow().clone()
            } else {
                lp.borrow().clone()
            };
            let idx = TRIGGER_EFFECTS
                .iter()
                .position(|(k, _)| *k == p.kind)
                .unwrap_or(0) as u32;
            if dd.selected() != idx {
                dd.set_selected(idx);
            }

            let kind = p.kind.as_str();
            let (show_s, s_min, s_max, s_t) = match kind {
                "Feedback" => (true, 0.0, 9.0, "起始行程"),
                "Weapon" => (true, 2.0, 7.0, "起始位置"),
                "Bow" => (true, 0.0, 6.0, "起拉位置"),
                "SlopeFeedback" => (true, 0.0, 8.0, "起始位置"),
                "Vibration" => (true, 0.0, 9.0, "起始行程"),
                _ => (false, 0.0, 9.0, "起始位置"),
            };
            let (show_e, e_min, e_max, e_t) = match kind {
                "Weapon" => (true, 3.0, 8.0, "击发结束位置"),
                "Bow" => (true, 1.0, 8.0, "满弓位置"),
                "SlopeFeedback" => (true, 1.0, 9.0, "结束位置"),
                _ => (false, 1.0, 9.0, "结束位置"),
            };
            let (show_f, f_t) = match kind {
                "Feedback" => (true, "阻力强度"),
                "Weapon" => (true, "扳机墙阻力"),
                "Bow" => (true, "拉弓阻力"),
                "SlopeFeedback" => (true, "起始阻力"),
                "Vibration" => (true, "震动振幅"),
                _ => (false, "阻力强度"),
            };

            let clamped_s = p.start.clamp(s_min, s_max);
            let clamped_e = if show_e {
                p.end.clamp((clamped_s + 1.0).max(e_min), e_max)
            } else {
                p.end
            };

            s_row.set_visible(show_s);
            s_title.set_text(s_t);
            s_sc.set_range(s_min, s_max);
            s_sc.set_increments(1.0, 1.0);
            s_sc.set_value(clamped_s);
            s_lbl.set_text(&format!("第 {:.0} 段", clamped_s));

            e_row.set_visible(show_e);
            e_title.set_text(e_t);
            e_sc.set_range(e_min, e_max);
            e_sc.set_increments(1.0, 1.0);
            e_sc.set_value(clamped_e);
            e_lbl.set_text(&format!("第 {:.0} 段", clamped_e));

            f_row.set_visible(show_f);
            f_title.set_text(f_t);
            f_sc.set_value(p.force.clamp(1.0, 8.0));
            f_lbl.set_text(&format!("{:.0} / 8", p.force.clamp(1.0, 8.0)));

            ef_row.set_visible(kind == "SlopeFeedback");
            ef_sc.set_value(p.end_force.clamp(1.0, 8.0));
            ef_lbl.set_text(&format!("{:.0} / 8", p.end_force.clamp(1.0, 8.0)));

            sn_row.set_visible(kind == "Bow");
            sn_sc.set_value(p.snap.clamp(1.0, 8.0));
            sn_lbl.set_text(&format!("{:.0} / 8", p.snap.clamp(1.0, 8.0)));

            fq_row.set_visible(kind == "Vibration");
            fq_sc.set_value(p.freq_hz.clamp(5.0, 60.0));
            fq_lbl.set_text(&format!("{:.0} Hz", p.freq_hz.clamp(5.0, 60.0)));

            {
                let mut c = curve.borrow_mut();
                c.mode = p.kind.clone();
                c.start = clamped_s;
                c.end = clamped_e;
                c.force = p.force.clamp(1.0, 8.0);
                c.end_force = p.end_force.clamp(1.0, 8.0);
                c.snap = p.snap.clamp(1.0, 8.0);
                c.freq_hz = p.freq_hz.clamp(5.0, 60.0);
                c.side_label = match side.get() {
                    1 => "L2 左扳机".into(),
                    2 => "R2 右扳机".into(),
                    _ => "L2 + R2".into(),
                };
            }
            graph.queue_draw();
            syncing.set(false);
        })
    };

    // Helper: persist active TrigParams to dualfusiond (debounced 35ms)
    let send_trig: Rc<dyn Fn()> = {
        let lp = left_params.clone();
        let rp = right_params.clone();
        let side = edit_side.clone();
        let sock = socket.clone();
        let pid_c = pid.clone();
        let seq_cell = trig_seq.clone();
        Rc::new(move || {
            let seq = seq_cell.get().wrapping_add(1);
            seq_cell.set(seq);
            let is_sync = side.get() == 0;
            let left_val = encode_trig_json(&lp.borrow());
            let right_val = if is_sync {
                left_val.clone()
            } else {
                encode_trig_json(&rp.borrow())
            };
            let is_active = left_val != json!("Off") || right_val != json!("Off");
            let sock_c = sock.clone();
            let pid_send = pid_c.clone();
            let seq_c = seq_cell.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(35), move || {
                if seq_c.get() != seq {
                    return;
                }
                call_rpc_async(
                    sock_c,
                    "profile_patch",
                    vec![
                        json!({
                            "adaptive_triggers": {
                                "sync": is_sync,
                                "left": left_val,
                                "right": right_val
                            },
                            "override_native_triggers": is_active
                        }),
                        json!(pid_send),
                    ],
                    |_| {},
                );
            });
        })
    };

    refresh_trig_ui();

    // Wire side selector buttons (L2+R2 同步 / 单独 L2 / 单独 R2)
    for (idx, btn) in [
        (0u8, btn_sync.clone()),
        (1u8, btn_l2.clone()),
        (2u8, btn_r2.clone()),
    ] {
        let side = edit_side.clone();
        let b0 = btn_sync.clone();
        let b1 = btn_l2.clone();
        let b2 = btn_r2.clone();
        let lp = left_params.clone();
        let rp = right_params.clone();
        let r_ui = refresh_trig_ui.clone();
        let send = send_trig.clone();
        btn.connect_clicked(move |_| {
            side.set(idx);
            for (i, b) in [(0u8, &b0), (1u8, &b1), (2u8, &b2)] {
                if i == idx {
                    b.add_css_class("df-active");
                } else {
                    b.remove_css_class("df-active");
                }
            }
            if idx == 0 {
                *rp.borrow_mut() = lp.borrow().clone();
                send();
            }
            r_ui();
        });
    }

    // Helper: mutate active side's TrigParams, refresh graph/UI, and dispatch RPC
    let update_active = {
        let lp = left_params.clone();
        let rp = right_params.clone();
        let side = edit_side.clone();
        let r_ui = refresh_trig_ui.clone();
        let send = send_trig.clone();
        Rc::new(move |mutator: Box<dyn FnOnce(&mut TrigParams)>| {
            let s = side.get();
            if s == 2 {
                mutator(&mut rp.borrow_mut());
            } else {
                mutator(&mut lp.borrow_mut());
                if s == 0 {
                    *rp.borrow_mut() = lp.borrow().clone();
                }
            }
            r_ui();
            send();
        })
    };

    {
        let syncing = syncing_trig.clone();
        let upd = update_active.clone();
        eff_dd.connect_selected_notify(move |dd| {
            if syncing.get() {
                return;
            }
            let kind = TRIGGER_EFFECTS
                .get(dd.selected() as usize)
                .map(|x| x.0)
                .unwrap_or("Off")
                .to_string();
            upd(Box::new(move |p| {
                p.kind = kind.clone();
                // Provide sensible default span when switching into zoned modes
                match kind.as_str() {
                    "Weapon" => {
                        p.start = p.start.clamp(2.0, 6.0);
                        p.end = p.end.clamp(p.start + 1.0, 8.0);
                    }
                    "Bow" => {
                        p.start = p.start.clamp(0.0, 5.0);
                        p.end = p.end.clamp(p.start + 1.0, 8.0);
                    }
                    "SlopeFeedback" => {
                        p.start = p.start.clamp(0.0, 7.0);
                        p.end = p.end.clamp(p.start + 1.0, 9.0);
                    }
                    _ => {}
                }
            }));
        });
    }
    {
        let syncing = syncing_trig.clone();
        let upd = update_active.clone();
        start_sc.connect_value_changed(move |sc| {
            if syncing.get() {
                return;
            }
            let v = sc.value().round();
            upd(Box::new(move |p| {
                p.start = v;
                let max_end = if p.kind == "SlopeFeedback" { 9.0 } else { 8.0 };
                if matches!(p.kind.as_str(), "Weapon" | "Bow" | "SlopeFeedback") && p.end <= p.start
                {
                    p.end = (p.start + 1.0).min(max_end);
                }
            }));
        });
    }
    {
        let syncing = syncing_trig.clone();
        let upd = update_active.clone();
        end_sc.connect_value_changed(move |sc| {
            if syncing.get() {
                return;
            }
            let v = sc.value().round();
            upd(Box::new(move |p| {
                p.end = v;
                let min_start = if p.kind == "Weapon" { 2.0 } else { 0.0 };
                if matches!(p.kind.as_str(), "Weapon" | "Bow" | "SlopeFeedback") && p.start >= p.end
                {
                    p.start = (p.end - 1.0).max(min_start);
                }
            }));
        });
    }
    {
        let syncing = syncing_trig.clone();
        let upd = update_active.clone();
        force_sc.connect_value_changed(move |sc| {
            if syncing.get() {
                return;
            }
            let v = sc.value().round();
            upd(Box::new(move |p| p.force = v));
        });
    }
    {
        let syncing = syncing_trig.clone();
        let upd = update_active.clone();
        end_force_sc.connect_value_changed(move |sc| {
            if syncing.get() {
                return;
            }
            let v = sc.value().round();
            upd(Box::new(move |p| p.end_force = v));
        });
    }
    {
        let syncing = syncing_trig.clone();
        let upd = update_active.clone();
        snap_sc.connect_value_changed(move |sc| {
            if syncing.get() {
                return;
            }
            let v = sc.value().round();
            upd(Box::new(move |p| p.snap = v));
        });
    }
    {
        let syncing = syncing_trig.clone();
        let upd = update_active.clone();
        freq_sc.connect_value_changed(move |sc| {
            if syncing.get() {
                return;
            }
            let v = sc.value().round();
            upd(Box::new(move |p| p.freq_hz = v));
        });
    }

    let hair_on = prof
        .pointer("/r2_trigger/hair_trigger")
        .is_some_and(|v| !v.is_null());
    let (hair_row, hair_sw) = switch_row("短行程扳机 (Hair Trigger)", None, hair_on);
    t_grp.append(&hair_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        hair_sw.connect_state_set(move |_, active| {
            let v = if active { json!(0.15) } else { Value::Null };
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![
                    json!({"l2_trigger": {"hair_trigger": v}, "r2_trigger": {"hair_trigger": v}}),
                    json!(pid_c),
                ],
                |_| {},
            );
            glib::Propagation::Proceed
        });
    }

    let imp_on = prof
        .get("xbox_impulse_triggers")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let (imp_row, imp_sw) = switch_row("Xbox 扳机震动转阻力", None, imp_on);
    t_grp.append(&imp_row);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        imp_sw.connect_state_set(move |_, active| {
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![json!({"xbox_impulse_triggers": active}), json!(pid_c)],
                |_| {},
            );
            glib::Propagation::Proceed
        });
    }

    let test_trig_btn = Button::with_label("测试扳机脉冲");
    test_trig_btn.add_css_class("df-btn");
    {
        let sock = socket.clone();
        test_trig_btn.connect_clicked(move |_| {
            call_rpc_async(sock.clone(), "test", vec![json!("triggers")], |_| {});
        });
    }
    t_grp.append(&test_trig_btn);
    trig_tab.append(&t_grp);

    // Tab 2: Audio & 4ch A2H DSP
    let audio_tab = GtkBox::new(Orientation::Vertical, 8);
    audio_tab.append(&section_label("PipeWire · 4ch 音频转触觉 (A2H)"));
    let a_grp = group_box();
    let a2h = data
        .state
        .as_ref()
        .and_then(|s| s.get("audio_to_haptics"))
        .cloned()
        .unwrap_or_else(|| json!({}));
    let a2h_en = a2h.get("enabled").and_then(Value::as_bool).unwrap_or(false);
    let a2h_gain = (a2h.get("gain").and_then(Value::as_f64).unwrap_or(1.0) * 100.0).round();
    let a2h_lp = a2h
        .get("lowpass_hz")
        .and_then(Value::as_f64)
        .unwrap_or(180.0);
    let a2h_hp = a2h
        .get("highpass_hz")
        .and_then(Value::as_f64)
        .unwrap_or(25.0);
    let a2h_th = (a2h.get("threshold").and_then(Value::as_f64).unwrap_or(0.02) * 100.0).round();

    let (aen_row, aen_sw) = switch_row("开启桌面音频转触觉", None, a2h_en);
    a_grp.append(&aen_row);
    let (gain_row, gain_sc, gain_lbl) = slider_row(
        "触觉增益",
        20.0,
        250.0,
        5.0,
        a2h_gain,
        &format!("{a2h_gain:.0}%"),
    );
    a_grp.append(&gain_row);
    let (lp_row, lp_sc, lp_lbl) = slider_row(
        "低通截止频率",
        60.0,
        320.0,
        5.0,
        a2h_lp,
        &format!("{a2h_lp:.0} Hz"),
    );
    a_grp.append(&lp_row);
    let (hp_row, hp_sc, hp_lbl) = slider_row(
        "高通截止频率",
        10.0,
        80.0,
        5.0,
        a2h_hp,
        &format!("{a2h_hp:.0} Hz"),
    );
    a_grp.append(&hp_row);
    let (th_row, th_sc, th_lbl) =
        slider_row("噪声门限", 0.0, 20.0, 1.0, a2h_th, &format!("{a2h_th:.0}%"));
    a_grp.append(&th_row);

    let send_a2h: Rc<dyn Fn()> = {
        let sw = aen_sw.clone();
        let g = gain_sc.clone();
        let lp = lp_sc.clone();
        let hp = hp_sc.clone();
        let th = th_sc.clone();
        let sock = socket.clone();
        Rc::new(move || {
            call_rpc_async(
                sock.clone(),
                "set_audio_to_haptics",
                vec![
                    json!(sw.is_active()),
                    json!(g.value() / 100.0),
                    json!(lp.value().round() as u64),
                    json!(th.value() / 100.0),
                    json!(hp.value().round() as u64),
                ],
                |_| {},
            );
        })
    };
    {
        let s = send_a2h.clone();
        aen_sw.connect_state_set(move |_, _| {
            let s2 = s.clone();
            glib::idle_add_local_once(move || s2());
            glib::Propagation::Proceed
        });
    }
    {
        let s = send_a2h.clone();
        gain_sc.connect_value_changed(move |sc| {
            gain_lbl.set_text(&format!("{:.0}%", sc.value().round()));
            s();
        });
    }
    {
        let s = send_a2h.clone();
        lp_sc.connect_value_changed(move |sc| {
            lp_lbl.set_text(&format!("{:.0} Hz", sc.value().round()));
            s();
        });
    }
    {
        let s = send_a2h.clone();
        hp_sc.connect_value_changed(move |sc| {
            hp_lbl.set_text(&format!("{:.0} Hz", sc.value().round()));
            s();
        });
    }
    {
        let s = send_a2h.clone();
        th_sc.connect_value_changed(move |sc| {
            th_lbl.set_text(&format!("{:.0}%", sc.value().round()));
            s();
        });
    }
    audio_tab.append(&a_grp);

    // Tab 3: Lightbar & Edge Persona (crash-proof inline RGB sliders!)
    let light_tab = GtkBox::new(Orientation::Vertical, 8);
    light_tab.append(&section_label("灯条颜色"));
    let l_grp = group_box();

    let cur_light = prof
        .get("lightbar_mode")
        .and_then(Value::as_str)
        .unwrap_or("CustomRgb");
    let preset_box1 = GtkBox::new(Orientation::Horizontal, 6);
    preset_box1.set_homogeneous(true);
    let preset_box2 = GtkBox::new(Orientation::Horizontal, 6);
    preset_box2.set_homogeneous(true);
    for (i, (key, label)) in LIGHT_PRESETS.iter().enumerate() {
        let b = Button::with_label(label);
        b.add_css_class("df-btn");
        if cur_light == *key {
            b.add_css_class("df-active");
        }
        let k = *key;
        let sock = socket.clone();
        let pid_c = pid.clone();
        let r = on_refresh.clone();
        b.connect_clicked(move |_| {
            let r2 = r.clone();
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![json!({"lightbar_mode": k}), json!(pid_c)],
                move |_| r2(),
            );
        });
        if i < 3 {
            preset_box1.append(&b);
        } else {
            preset_box2.append(&b);
        }
    }
    l_grp.append(&preset_box1);
    l_grp.append(&preset_box2);

    let init_rgb = prof
        .pointer("/lightbar_mode/CustomRgb")
        .and_then(Value::as_array)
        .filter(|a| a.len() == 3)
        .map(|a| {
            [
                a[0].as_f64().unwrap_or(221.0),
                a[1].as_f64().unwrap_or(184.0),
                a[2].as_f64().unwrap_or(152.0),
            ]
        })
        .unwrap_or([221.0, 184.0, 152.0]);
    let rgb_state = Rc::new(RefCell::new(init_rgb));
    let hex_lbl = Label::new(Some(&format!(
        "自定义 RGB  #{:02X}{:02X}{:02X}",
        init_rgb[0] as u8, init_rgb[1] as u8, init_rgb[2] as u8
    )));
    hex_lbl.set_halign(Align::Start);
    hex_lbl.add_css_class("df-muted");
    l_grp.append(&hex_lbl);

    let (rr, rsc, rlbl) = slider_row(
        "R (红)",
        0.0,
        255.0,
        5.0,
        init_rgb[0],
        &format!("{:.0}", init_rgb[0]),
    );
    let (gr, gsc, glbl) = slider_row(
        "G (绿)",
        0.0,
        255.0,
        5.0,
        init_rgb[1],
        &format!("{:.0}", init_rgb[1]),
    );
    let (br, bsc, blbl) = slider_row(
        "B (蓝)",
        0.0,
        255.0,
        5.0,
        init_rgb[2],
        &format!("{:.0}", init_rgb[2]),
    );
    l_grp.append(&rr);
    l_grp.append(&gr);
    l_grp.append(&br);

    for (idx, sc, lbl) in [(0usize, rsc, rlbl), (1, gsc, glbl), (2, bsc, blbl)] {
        let st = rgb_state.clone();
        let hl = hex_lbl.clone();
        let sock = socket.clone();
        let pid_c = pid.clone();
        sc.connect_value_changed(move |s| {
            let v = s.value().round();
            lbl.set_text(&format!("{v:.0}"));
            let mut rgb = st.borrow_mut();
            rgb[idx] = v;
            let [r, g, b] = [rgb[0] as u8, rgb[1] as u8, rgb[2] as u8];
            hl.set_text(&format!("自定义 RGB  #{r:02X}{g:02X}{b:02X}"));
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![
                    json!({"lightbar_mode": {"CustomRgb": [r, g, b]}}),
                    json!(pid_c),
                ],
                |_| {},
            );
        });
    }
    light_tab.append(&l_grp);

    light_tab.append(&section_label("高级虚拟身份"));
    let edge_grp = group_box();
    let edge_on = prof
        .get("edge_persona")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let (erow, esw) = switch_row(
        "伪装 DualSense Edge (PID 0DF2)",
        Some("在虚拟 DS5 模式下向游戏暴露 Edge 身份"),
        edge_on,
    );
    edge_grp.append(&erow);
    {
        let sock = socket.clone();
        let pid_c = pid.clone();
        esw.connect_state_set(move |_, active| {
            call_rpc_async(
                sock.clone(),
                "profile_patch",
                vec![json!({"edge_persona": active}), json!(pid_c)],
                |_| {},
            );
            glib::Propagation::Proceed
        });
    }
    light_tab.append(&edge_grp);

    match single_section {
        Some("trig") => make_single_shell(
            "自适应扳机",
            "TRIGGERS · L2 / R2 阻力曲线",
            trig_tab,
            on_back,
            on_close,
        ),
        Some("a2h") => make_single_shell(
            "音频触觉 A2H",
            "4CH DSP · 蓝牙音频与低频触觉",
            audio_tab,
            on_back,
            on_close,
        ),
        Some("led") => make_single_shell(
            "灯条色彩",
            "LIGHTBAR · 灯条拟态与 Edge 身份",
            light_tab,
            on_back,
            on_close,
        ),
        _ => make_tab_shell(
            "高级手感",
            "自适应扳机、4ch A2H 触觉与灯条拟态",
            &[
                ("triggers", "自适应扳机", trig_tab),
                ("audio", "音频与 A2H", audio_tab),
                ("lightbar", "灯条与拟态", light_tab),
            ],
            on_back,
            on_close,
        ),
    }
}

/// Builds the `硬件测试` in-place subpage with live Cairo DualSense telemetry + 4ch counters.
pub fn build_test_page(
    data: &AppData,
    socket: PathBuf,
    tel_state: Rc<RefCell<PadTelemetry>>,
    on_back: Rc<dyn Fn()>,
    on_close: Rc<dyn Fn()>,
) -> (GtkBox, gtk4::DrawingArea, Label) {
    tel_state.borrow_mut().accent = theme::accent_rgb(data.accent_preset());

    let map_tab = GtkBox::new(Orientation::Vertical, 8);
    let map_grp = group_box();
    let map_area = build_controller_map(tel_state);
    map_grp.append(&map_area);
    let stats_lbl = Label::new(Some("L: 128, 128   R: 128, 128   L2: 0%   R2: 0%"));
    stats_lbl.add_css_class("df-codebox");
    stats_lbl.set_halign(Align::Fill);
    map_grp.append(&stats_lbl);
    map_tab.append(&map_grp);

    let pulse_grp = group_box();
    let p_row = GtkBox::new(Orientation::Horizontal, 6);
    p_row.set_homogeneous(true);
    for (lbl, method, args) in [
        (
            "触觉脉冲",
            "trigger_test",
            vec![json!("haptics_both"), json!(600)],
        ),
        (
            "扳机脉冲",
            "trigger_test",
            vec![json!("triggers"), json!(600)],
        ),
        ("扬声器音", "speaker_test", vec![json!(600)]),
    ] {
        let b = Button::with_label(lbl);
        b.add_css_class("df-btn");
        let sock = socket.clone();
        b.connect_clicked(move |_| {
            call_rpc_async(sock.clone(), method, args.clone(), |_| {});
        });
        p_row.append(&b);
    }
    pulse_grp.append(&p_row);
    map_tab.append(&pulse_grp);

    // Tab 2: 4ch Link & Ops Log
    let log_tab = GtkBox::new(Orientation::Vertical, 8);
    let log_grp = group_box();
    let log_lbl = Label::new(Some("正在读取 4ch 链路与输入日志…"));
    log_lbl.add_css_class("df-codebox");
    log_lbl.set_wrap(true);
    log_lbl.set_xalign(0.0);
    log_grp.append(&log_lbl);

    let btn_row = GtkBox::new(Orientation::Horizontal, 8);
    btn_row.set_homogeneous(true);
    let reload_btn = Button::with_label("刷新日志");
    reload_btn.add_css_class("df-btn");
    let clear_btn = Button::with_label("清空日志");
    clear_btn.add_css_class("df-btn");
    btn_row.append(&reload_btn);
    btn_row.append(&clear_btn);
    log_grp.append(&btn_row);
    log_tab.append(&log_grp);

    let fetch_log: Rc<dyn Fn()> = {
        let sock = socket.clone();
        let ll = log_lbl.clone();
        Rc::new(move || {
            let ll2 = ll.clone();
            call_rpc_async(sock.clone(), "get_ops_log", vec![json!(16)], move |res| {
                let text = res
                    .get("data")
                    .and_then(Value::as_array)
                    .filter(|a| !a.is_empty())
                    .map(|arr| {
                        arr.iter()
                            .rev()
                            .filter_map(|e| {
                                let ts = e.get("timestamp_us")?.as_u64()? / 1000;
                                let raw = e.get("raw_input")?.as_str()?;
                                let out = e.get("mapped_output")?.as_str()?;
                                Some(format!("{ts}ms · {raw} → {out}"))
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_else(|| "暂无最近控制与输入日志。".into());
                ll2.set_text(&text);
            });
        })
    };
    fetch_log();
    {
        let fl = fetch_log.clone();
        reload_btn.connect_clicked(move |_| fl());
    }
    {
        let sock = socket.clone();
        let fl = fetch_log.clone();
        clear_btn.connect_clicked(move |_| {
            let fl2 = fl.clone();
            call_rpc_async(sock.clone(), "clear_ops_log", vec![], move |_| fl2());
        });
    }

    let shell = make_tab_shell(
        "硬件测试",
        "实时手柄图示、脉冲自检与输入日志",
        &[("map", "手柄图示", map_tab), ("log", "输入日志", log_tab)],
        on_back,
        on_close,
    );
    (shell, map_area, stats_lbl)
}

/// Builds the `软件设置` in-place subpage (General | Appearance | System | Debug | About).
pub fn build_settings_page(
    data: &AppData,
    socket: PathBuf,
    window: ApplicationWindow,
    on_back: Rc<dyn Fn()>,
    on_close: Rc<dyn Fn()>,
    on_refresh: Rc<dyn Fn()>,
) -> GtkBox {
    let set = data.settings.clone().unwrap_or_else(|| json!({}));

    // Tab 1: General
    let gen_tab = GtkBox::new(Orientation::Vertical, 8);
    gen_tab.append(&section_label("语言与方案"));
    let g1 = group_box();
    let langs = ["system", "zh_cn", "en"];
    let lang_labels = ["跟随系统", "简体中文", "English"];
    let l_idx = set
        .get("language")
        .and_then(Value::as_str)
        .and_then(|s| langs.iter().position(|x| *x == s))
        .unwrap_or(0) as u32;
    let (lrow, ldd) = dropdown_row("界面语言", &lang_labels, l_idx);
    g1.append(&lrow);
    {
        let sock = socket.clone();
        let r = on_refresh.clone();
        ldd.connect_selected_notify(move |dd| {
            if let Some(k) = langs.get(dd.selected() as usize) {
                let r2 = r.clone();
                call_rpc_async(
                    sock.clone(),
                    "set_app_settings",
                    vec![json!({"language": k})],
                    move |_| r2(),
                );
            }
        });
    }

    let auto_sw_val = set
        .get("auto_switch")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let (as_row, as_sw) = switch_row("按前台游戏自动切换方案", None, auto_sw_val);
    g1.append(&as_row);
    {
        let sock = socket.clone();
        as_sw.connect_state_set(move |_, active| {
            call_rpc_async(
                sock.clone(),
                "set_app_settings",
                vec![json!({"auto_switch": active})],
                |_| {},
            );
            glib::Propagation::Proceed
        });
    }
    gen_tab.append(&g1);

    gen_tab.append(&section_label("游戏内浮窗与快捷轮盘"));
    let g2 = group_box();
    let hud_en = set
        .get("hud_enabled")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let (hud_row, hud_sw) = switch_row("状态变更浮窗 (HUD)", None, hud_en);
    g2.append(&hud_row);
    {
        let sock = socket.clone();
        hud_sw.connect_state_set(move |_, active| {
            call_rpc_async(
                sock.clone(),
                "set_app_settings",
                vec![json!({"hud_enabled": active})],
                |_| {},
            );
            glib::Propagation::Proceed
        });
    }
    let rad_keys = [
        "MuteHold",
        "PsOptions",
        "PsCreate",
        "TouchOptions",
        "L1R1Options",
        "Disabled",
    ];
    let rad_labels = [
        "长按静音键",
        "PS + Options",
        "PS + Create",
        "触控板 + Options",
        "L1 + R1 + Options",
        "禁用",
    ];
    let r_idx = set
        .get("radial_trigger")
        .and_then(Value::as_str)
        .and_then(|s| rad_keys.iter().position(|x| *x == s))
        .unwrap_or(0) as u32;
    let (rad_row, rad_dd) = dropdown_row("快捷轮盘呼出键", &rad_labels, r_idx);
    g2.append(&rad_row);
    {
        let sock = socket.clone();
        rad_dd.connect_selected_notify(move |dd| {
            if let Some(k) = rad_keys.get(dd.selected() as usize) {
                call_rpc_async(
                    sock.clone(),
                    "set_app_settings",
                    vec![json!({"radial_trigger": k})],
                    |_| {},
                );
            }
        });
    }
    gen_tab.append(&g2);

    // Tab 2: Appearance (Flyout Anchor + Accent + Surface + Scale)
    let app_tab = GtkBox::new(Orientation::Vertical, 8);
    app_tab.append(&section_label("主题与浮窗位置"));
    let a1 = group_box();
    let cur_prefs = prefs::load_prefs();
    let (lt_row, lt_sw) = switch_row(
        "Nothing Light 浅色纸感主题",
        Some("切换哑光黑曜石 / 浅色纸感双主题"),
        cur_prefs.light_theme,
    );
    a1.append(&lt_row);
    {
        let r = on_refresh.clone();
        lt_sw.connect_state_set(move |_, active| {
            let mut p = prefs::load_prefs();
            p.light_theme = active;
            prefs::save_prefs(p);
            r();
            glib::Propagation::Proceed
        });
    }

    let rad_preview_btn = Button::with_label("◎ 打开随摇杆聚焦轮盘 HUD");
    rad_preview_btn.add_css_class("df-btn");
    {
        let sock = socket.clone();
        rad_preview_btn.connect_clicked(move |_| {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe)
                    .arg("--socket")
                    .arg(&sock)
                    .arg("--radial")
                    .arg("--radial-preview")
                    .spawn();
            }
        });
    }
    a1.append(&rad_preview_btn);

    let a_idx = ANCHOR_ITEMS
        .iter()
        .position(|(a, _)| *a == cur_prefs.anchor)
        .unwrap_or(0) as u32;
    let a_labels: Vec<&str> = ANCHOR_ITEMS.iter().map(|x| x.1).collect();
    let (anc_row, anc_dd) = dropdown_row("浮窗贴靠位置", &a_labels, a_idx);
    a1.append(&anc_row);
    {
        let win = window.clone();
        anc_dd.connect_selected_notify(move |dd| {
            if let Some((next, _)) = ANCHOR_ITEMS.get(dd.selected() as usize) {
                let mut p = prefs::load_prefs();
                p.anchor = *next;
                prefs::save_prefs(p);
                layer::update_anchor(&win, *next);
            }
        });
    }

    let surfs = ["solid", "frosted", "ultra"];
    let surf_labels = ["实底（默认）", "磨砂", "极透"];
    let s_idx = surfs
        .iter()
        .position(|x| *x == data.surface_style())
        .unwrap_or(0) as u32;
    let (surf_row, surf_dd) = dropdown_row("玻璃材质", &surf_labels, s_idx);
    a1.append(&surf_row);
    {
        let sock = socket.clone();
        let r = on_refresh.clone();
        surf_dd.connect_selected_notify(move |dd| {
            if let Some(k) = surfs.get(dd.selected() as usize) {
                let r2 = r.clone();
                call_rpc_async(
                    sock.clone(),
                    "set_app_settings",
                    vec![json!({"surface_style": k})],
                    move |_| r2(),
                );
            }
        });
    }

    let scales = ["compact", "standard", "comfortable"];
    let scale_labels = ["紧凑", "标准（默认）", "舒适"];
    let sc_idx = scales
        .iter()
        .position(|x| *x == data.ui_scale())
        .unwrap_or(1) as u32;
    let (sc_row, sc_dd) = dropdown_row("界面缩放", &scale_labels, sc_idx);
    a1.append(&sc_row);
    {
        let sock = socket.clone();
        let r = on_refresh.clone();
        sc_dd.connect_selected_notify(move |dd| {
            if let Some(k) = scales.get(dd.selected() as usize) {
                let r2 = r.clone();
                call_rpc_async(
                    sock.clone(),
                    "set_app_settings",
                    vec![json!({"ui_scale": k})],
                    move |_| r2(),
                );
            }
        });
    }
    app_tab.append(&a1);

    app_tab.append(&section_label("主题强调色"));
    let a2 = group_box();
    let acc_row1 = GtkBox::new(Orientation::Horizontal, 6);
    acc_row1.set_homogeneous(true);
    let acc_row2 = GtkBox::new(Orientation::Horizontal, 6);
    acc_row2.set_homogeneous(true);
    for (i, (key, label)) in ACCENT_ITEMS.iter().enumerate() {
        let b = Button::with_label(label);
        b.add_css_class("df-btn");
        if data.accent_preset() == *key {
            b.add_css_class("df-active");
        }
        let k = *key;
        let sock = socket.clone();
        let r = on_refresh.clone();
        b.connect_clicked(move |_| {
            let r2 = r.clone();
            call_rpc_async(
                sock.clone(),
                "set_app_settings",
                vec![json!({"accent_preset": k})],
                move |_| r2(),
            );
        });
        if i < 3 {
            acc_row1.append(&b);
        } else {
            acc_row2.append(&b);
        }
    }
    a2.append(&acc_row1);
    a2.append(&acc_row2);
    app_tab.append(&a2);

    // Tab 3: System & Drivers
    let sys_tab = GtkBox::new(Orientation::Vertical, 8);
    sys_tab.append(&section_label("USB 1000Hz 回报率超频"));
    let s1 = group_box();
    let oc_sub = format!(
        "jspoll {} · 实测 {} Hz",
        data.poll_info
            .as_ref()
            .and_then(|p| p.get("active_module_jspoll"))
            .and_then(Value::as_u64)
            .map(|v| v.to_string())
            .unwrap_or_else(|| "?".into()),
        data.hz()
    );
    let (oc_row, oc_sw) = switch_row("⚡ USB 1000Hz 超频", Some(&oc_sub), data.oc_enabled());
    oc_sw.set_sensitive(data.oc_can_toggle());
    s1.append(&oc_row);
    {
        let sock = socket.clone();
        let r = on_refresh.clone();
        oc_sw.connect_state_set(move |_, active| {
            let r2 = r.clone();
            call_rpc_async(
                sock.clone(),
                "set_usb_polling",
                vec![json!(active)],
                move |_| r2(),
            );
            glib::Propagation::Proceed
        });
    }
    sys_tab.append(&s1);

    sys_tab.append(&section_label("Linux 内核与权限自检"));
    let s2 = group_box();
    let health_box = GtkBox::new(Orientation::Vertical, 6);
    let health_loading = Label::new(Some("正在检测系统环境…"));
    health_loading.add_css_class("df-muted");
    health_box.append(&health_loading);
    s2.append(&health_box);
    sys_tab.append(&s2);
    {
        let hb = health_box.clone();
        call_rpc_async(socket.clone(), "get_system_health", vec![], move |res| {
            while let Some(c) = hb.first_child() {
                hb.remove(&c);
            }
            if let Some(d) = res.get("data") {
                for (name, ok) in [
                    (
                        "UHID (虚拟 DualSense)",
                        d.get("uhid_accessible")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    ),
                    (
                        "uinput (Xbox / DS4 / 键鼠)",
                        d.get("uinput_accessible")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    ),
                    (
                        "hidraw 节点",
                        d.get("hidraw_count").and_then(Value::as_u64).unwrap_or(0) > 0,
                    ),
                    (
                        "PipeWire 4ch 音频",
                        d.get("pipewire_online")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    ),
                    (
                        "ACL 防双输入辅助",
                        d.get("acl_helper_present")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    ),
                    (
                        "usbhid.jspoll 超频",
                        d.get("jspoll_ready")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    ),
                ] {
                    let row = GtkBox::new(Orientation::Horizontal, 8);
                    let l = Label::new(Some(name));
                    l.set_hexpand(true);
                    l.set_halign(Align::Start);
                    let r = Label::new(Some(if ok { "✓ 就绪" } else { "! 异常" }));
                    r.add_css_class(if ok { "df-ok" } else { "df-warn-txt" });
                    row.append(&l);
                    row.append(&r);
                    hb.append(&row);
                }
            }
        });
    }

    // Tab 4: Debug & Report
    let dbg_tab = GtkBox::new(Orientation::Vertical, 8);
    dbg_tab.append(&section_label("脱敏诊断报告"));
    let d1 = group_box();
    let rep_btn = Button::with_label("生成并复制诊断报告");
    rep_btn.add_css_class("df-btn");
    rep_btn.add_css_class("df-primary");
    let rep_lbl = Label::new(Some("点击上方按钮读取系统脱敏诊断信息。"));
    rep_lbl.add_css_class("df-codebox");
    rep_lbl.set_wrap(true);
    rep_lbl.set_xalign(0.0);
    d1.append(&rep_btn);
    d1.append(&rep_lbl);
    dbg_tab.append(&d1);
    {
        let sock = socket.clone();
        let rl = rep_lbl.clone();
        let copying = Rc::new(Cell::new(false));
        rep_btn.connect_clicked(move |btn| {
            if copying.get() {
                return;
            }
            copying.set(true);
            let rl2 = rl.clone();
            let c2 = copying.clone();
            let b2 = btn.clone();
            call_rpc_async(sock.clone(), "get_diagnostics_report", vec![], move |res| {
                c2.set(false);
                if let Some(txt) = res.pointer("/data/report").and_then(Value::as_str) {
                    rl2.set_text(txt);
                    b2.clipboard().set_text(txt);
                    b2.set_label("✓ 已复制到剪贴板");
                }
            });
        });
    }

    // Tab 5: About
    let abt_tab = GtkBox::new(Orientation::Vertical, 8);
    abt_tab.append(&section_label("关于 DualFusion Linux"));
    let ab1 = group_box();
    for (k, v) in [
        ("版本", env!("CARGO_PKG_VERSION")),
        ("图形引擎", "纯原生 GTK 4 + Cairo（零 WebKit）"),
        ("Wayland 贴边", "gtk4-layer-shell (wlr-layer-shell)"),
        ("托盘架构", "独立纯 Rust SNI 托盘 (~5 MiB 待机)"),
        ("开源协议", "MIT License"),
    ] {
        let row = GtkBox::new(Orientation::Horizontal, 8);
        let l = Label::new(Some(k));
        l.set_hexpand(true);
        l.set_halign(Align::Start);
        let r = Label::new(Some(v));
        r.add_css_class("df-muted");
        row.append(&l);
        row.append(&r);
        ab1.append(&row);
    }
    abt_tab.append(&ab1);

    let en = data.english();
    make_tab_shell(
        if en { "Settings" } else { "软件设置" },
        if en {
            "Language, appearance, drivers & debug"
        } else {
            "语言、软件界面、系统驱动与诊断调试"
        },
        &[
            ("general", if en { "General" } else { "通用" }, gen_tab),
            ("appearance", if en { "Style" } else { "界面" }, app_tab),
            ("system", if en { "System" } else { "系统" }, sys_tab),
            ("debug", if en { "Debug" } else { "调试" }, dbg_tab),
            ("about", if en { "About" } else { "关于" }, abt_tab),
        ],
        on_back,
        on_close,
    )
}
