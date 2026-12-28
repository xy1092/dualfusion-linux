use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, CssProvider, DrawingArea, EventControllerScroll,
    EventControllerScrollFlags, GestureClick, Label, MenuButton, Orientation, Overlay, Popover,
    Scale, Separator, Switch, WindowHandle, glib,
};
use serde_json::json;

use crate::draw::{OrbState, build_dual_orb};
use crate::model::{ARC_MODES, AppData, call_rpc_async, mode_info};
use crate::theme;

#[derive(Clone)]
pub struct PrimaryView {
    pub root: GtkBox,
    orb_state: Rc<RefCell<OrbState>>,
    orb_area: DrawingArea,
    profile_lbl: Label,
    profile_dot: Label,
    profile_list_box: GtkBox,
    profile_popover: Popover,
    pause_btn: Button,
    rail_btns: Vec<(&'static str, Button)>,
    readout_in: Label,
    readout_out: Label,
    tele_lbl: Label,
    bolt_btn: Button,
    shield_btn: Button,
    rumble_scale: Scale,
    rumble_val: Label,
    speaker_scale: Scale,
    speaker_val: Button,
    mute_btn: Button,
    touch_sw: Switch,
    a2h_sw: Switch,
    sync_lbl: Label,
    sync_ok: Label,
    // Optimistic convergence state
    opt_mode: Rc<RefCell<Option<String>>>,
    opt_mode_armed: Rc<Cell<bool>>,
    opt_mode_seq: Rc<Cell<u64>>,
    opt_hide: Rc<RefCell<Option<bool>>>,
    syncing_widgets: Rc<Cell<bool>>,
    css_provider: CssProvider,
    last_data: Rc<RefCell<AppData>>,
}

impl PrimaryView {
    pub fn build(
        socket: PathBuf,
        css_provider: CssProvider,
        on_open_page: Rc<dyn Fn(&str)>,
        on_refresh: Rc<dyn Fn()>,
        on_close: Rc<dyn Fn()>,
        on_quit: Rc<dyn Fn()>,
    ) -> Self {
        let root = GtkBox::new(Orientation::Vertical, 6);
        root.add_css_class("df-shell");
        root.set_hexpand(true);
        root.set_vexpand(true);

        let last_data = Rc::new(RefCell::new(AppData::default()));
        let opt_mode: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let opt_mode_armed = Rc::new(Cell::new(false));
        let opt_mode_seq = Rc::new(Cell::new(0u64));
        let opt_hide: Rc<RefCell<Option<bool>>> = Rc::new(RefCell::new(None));
        let syncing_widgets = Rc::new(Cell::new(false));

        // 1. Frameless draggable header (WindowHandle)
        let head_handle = WindowHandle::new();
        let head = GtkBox::new(Orientation::Horizontal, 6);
        head.set_valign(Align::Center);

        let profile_popover = Popover::new();
        let profile_list_box = GtkBox::new(Orientation::Vertical, 2);
        profile_list_box.set_size_request(164, -1);
        profile_popover.set_child(Some(&profile_list_box));

        let profile_btn_box = GtkBox::new(Orientation::Horizontal, 6);
        let profile_dot = Label::new(Some("●"));
        let profile_lbl = Label::new(Some("全局默认"));
        profile_lbl.add_css_class("df-profile-name");
        let auto_lbl = Label::new(Some("自动 ▾"));
        auto_lbl.add_css_class("df-muted");
        profile_btn_box.append(&profile_dot);
        profile_btn_box.append(&profile_lbl);
        profile_btn_box.append(&auto_lbl);

        let profile_menu_btn = MenuButton::new();
        profile_menu_btn.set_child(Some(&profile_btn_box));
        profile_menu_btn.set_popover(Some(&profile_popover));
        profile_menu_btn.add_css_class("df-profile-btn");
        head.append(&profile_menu_btn);

        let spacer = GtkBox::new(Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        head.append(&spacer);

        let pause_btn = Button::with_label("⏸");
        pause_btn.set_tooltip_text(Some("暂停 / 恢复输出"));
        pause_btn.add_css_class("df-flat");
        let close_btn = Button::with_label("✕");
        close_btn.set_tooltip_text(Some("收到托盘 (Esc)"));
        close_btn.add_css_class("df-flat");
        head.append(&pause_btn);
        head.append(&close_btn);
        head_handle.set_child(Some(&head));
        root.append(&head_handle);

        {
            let on_close = on_close.clone();
            close_btn.connect_clicked(move |_| on_close());
        }

        // 2. Hero: Centered Cairo Living Dual-Orb + Right-Side Curved 5-Mode Protocol Rail
        let orb_state = Rc::new(RefCell::new(OrbState::default()));
        let orb_area = build_dual_orb(orb_state.clone());
        orb_area.set_halign(Align::Center);
        orb_area.set_valign(Align::Center);
        orb_area.set_tooltip_text(Some("点击或滚动滚轮切换输出模式"));

        let rail_box = GtkBox::new(Orientation::Vertical, 2);
        rail_box.set_halign(Align::End);
        rail_box.set_valign(Align::Center);
        let mut rail_btns = Vec::new();
        for m in ARC_MODES {
            let b = Button::new();
            let row = GtkBox::new(Orientation::Horizontal, 6);
            let dot = Label::new(Some(if m.key == "direct" { "◎" } else { "●" }));
            dot.set_markup(&format!(
                "<span foreground=\"{}\">{}</span>",
                m.color_hex,
                if m.key == "direct" { "◎" } else { "●" }
            ));
            let txt = Label::new(Some(m.short_zh));
            row.append(&dot);
            row.append(&txt);
            b.set_child(Some(&row));
            b.set_margin_start(m.arc_indent);
            b.set_halign(Align::Start);
            b.add_css_class("df-rail-btn");
            rail_box.append(&b);
            rail_btns.push((m.key, b));
        }

        let hero_overlay = Overlay::new();
        hero_overlay.set_child(Some(&orb_area));
        hero_overlay.add_overlay(&rail_box);
        hero_overlay.set_size_request(-1, 144);
        root.append(&hero_overlay);

        // 3. Mode Readout: DualSense → 原生直连 / Xbox 360
        let readout = GtkBox::new(Orientation::Horizontal, 7);
        readout.set_halign(Align::Center);
        let readout_in = Label::new(Some("DualSense"));
        readout_in.add_css_class("df-readout-in");
        let readout_arrow = Label::new(Some("→"));
        readout_arrow.add_css_class("df-readout-arrow");
        let readout_out = Label::new(Some("原生直连"));
        readout_out.add_css_class("df-readout-out");
        readout.append(&readout_in);
        readout.append(&readout_arrow);
        readout.append(&readout_out);
        root.append(&readout);

        // 4. Telemetry Strip: ● USB · 1000 Hz ⚡ + 🛡 隐藏实体手柄
        let tele_row = GtkBox::new(Orientation::Horizontal, 6);
        tele_row.set_valign(Align::Center);
        let tele_lbl = Label::new(Some("● 等待连接"));
        tele_lbl.add_css_class("df-muted");
        let bolt_btn = Button::with_label("⚡");
        bolt_btn.set_tooltip_text(Some("点击切换 USB 1000Hz 超频"));
        bolt_btn.add_css_class("df-bolt");
        let tele_spacer = GtkBox::new(Orientation::Horizontal, 0);
        tele_spacer.set_hexpand(true);
        let shield_btn = Button::with_label("🛡 隐藏实体手柄");
        shield_btn.set_tooltip_text(Some("隐藏物理手柄以防游戏双输入"));
        shield_btn.add_css_class("df-shield");
        tele_row.append(&tele_lbl);
        tele_row.append(&bolt_btn);
        tele_row.append(&tele_spacer);
        tele_row.append(&shield_btn);
        root.append(&tele_row);

        let sep1 = Separator::new(Orientation::Horizontal);
        sep1.add_css_class("df-sep");
        root.append(&sep1);

        // 5. Unified Controls Section (always visible in Direct & Virtual modes!)
        let controls = GtkBox::new(Orientation::Vertical, 8);
        controls.set_vexpand(true);
        controls.set_valign(Align::Center);

        // Rumble row
        let rumble_row = GtkBox::new(Orientation::Horizontal, 8);
        rumble_row.set_valign(Align::Center);
        let r_lbl = Label::new(Some("震动"));
        let rumble_scale = crate::ui::make_linear_scale(0.0, 100.0, 5.0, 100.0);
        let rumble_val = Label::new(Some("100%"));
        rumble_val.set_width_chars(4);
        rumble_val.set_xalign(1.0);
        let pulse_btn = Button::with_label("∿");
        pulse_btn.set_tooltip_text(Some("触觉脉冲测试"));
        pulse_btn.add_css_class("df-flat");
        rumble_row.append(&r_lbl);
        rumble_row.append(&rumble_scale);
        rumble_row.append(&rumble_val);
        rumble_row.append(&pulse_btn);
        controls.append(&rumble_row);

        // Speaker volume row
        let spk_row = GtkBox::new(Orientation::Horizontal, 6);
        spk_row.set_valign(Align::Center);
        let s_lbl = Label::new(Some("音量"));
        let speaker_scale = crate::ui::make_linear_scale(0.0, 100.0, 5.0, 50.0);
        let speaker_val = Button::with_label("跟随");
        speaker_val.set_tooltip_text(Some("点击切换跟随系统音量"));
        speaker_val.add_css_class("df-flat");
        let mute_btn = Button::with_label("🎙");
        mute_btn.set_tooltip_text(Some("静音手柄麦克风"));
        mute_btn.add_css_class("df-flat");
        let chime_btn = Button::with_label("🔊");
        chime_btn.set_tooltip_text(Some("扬声器测试音"));
        chime_btn.add_css_class("df-flat");
        spk_row.append(&s_lbl);
        spk_row.append(&speaker_scale);
        spk_row.append(&speaker_val);
        spk_row.append(&mute_btn);
        spk_row.append(&chime_btn);
        controls.append(&spk_row);

        // Side-by-side Touchpad Mouse + A2H Haptics toggle chips
        let toggle_grid = GtkBox::new(Orientation::Horizontal, 8);
        toggle_grid.set_homogeneous(true);

        let touch_chip = GtkBox::new(Orientation::Horizontal, 6);
        touch_chip.add_css_class("df-toggle-chip");
        let touch_lbl = Label::new(Some("触控板鼠标"));
        touch_lbl.set_hexpand(true);
        touch_lbl.set_halign(Align::Start);
        let touch_sw = Switch::new();
        touch_sw.add_css_class("df-switch");
        touch_sw.set_valign(Align::Center);
        touch_chip.append(&touch_lbl);
        touch_chip.append(&touch_sw);

        let a2h_chip = GtkBox::new(Orientation::Horizontal, 6);
        a2h_chip.add_css_class("df-toggle-chip");
        let a2h_lbl = Label::new(Some("A2H 触觉"));
        a2h_lbl.set_hexpand(true);
        a2h_lbl.set_halign(Align::Start);
        let a2h_sw = Switch::new();
        a2h_sw.add_css_class("df-switch");
        a2h_sw.set_valign(Align::Center);
        a2h_chip.append(&a2h_lbl);
        a2h_chip.append(&a2h_sw);

        toggle_grid.append(&touch_chip);
        toggle_grid.append(&a2h_chip);
        controls.append(&toggle_grid);
        root.append(&controls);

        // 6. Two Action Entry Pills (always visible!)
        let entries = GtkBox::new(Orientation::Horizontal, 8);
        entries.set_homogeneous(true);
        let btn_controls = Button::with_label("⌨ 按键与摇杆配置  ›");
        btn_controls.add_css_class("df-entry");
        let btn_feel = Button::with_label("🎚 高级手感  ›");
        btn_feel.add_css_class("df-entry");
        entries.append(&btn_controls);
        entries.append(&btn_feel);
        root.append(&entries);

        let sep2 = Separator::new(Orientation::Horizontal);
        sep2.add_css_class("df-sep");
        root.append(&sep2);

        // 7. Consolidated Footer Bar
        let foot = GtkBox::new(Orientation::Horizontal, 4);
        foot.set_valign(Align::Center);
        let sync_ok = Label::new(Some("✓"));
        sync_ok.add_css_class("df-ok");
        let sync_lbl = Label::new(Some("正在连接…"));
        sync_lbl.add_css_class("df-muted");
        sync_lbl.set_hexpand(true);
        sync_lbl.set_halign(Align::Start);
        sync_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);

        let btn_test = Button::with_label("◎");
        btn_test.set_tooltip_text(Some("硬件测试与实时手柄图示"));
        btn_test.add_css_class("df-flat");
        let btn_refresh = Button::with_label("↻");
        btn_refresh.set_tooltip_text(Some("刷新状态"));
        btn_refresh.add_css_class("df-flat");
        let btn_settings = Button::with_label("⚙");
        btn_settings.set_tooltip_text(Some("软件设置"));
        btn_settings.add_css_class("df-flat");
        let btn_quit = Button::with_label("⏻");
        btn_quit.set_tooltip_text(Some("退出 DualFusion"));
        btn_quit.add_css_class("df-flat");

        foot.append(&sync_ok);
        foot.append(&sync_lbl);
        foot.append(&btn_test);
        foot.append(&btn_refresh);
        foot.append(&btn_settings);
        foot.append(&btn_quit);
        root.append(&foot);

        let view = Self {
            root,
            orb_state,
            orb_area,
            profile_lbl,
            profile_dot,
            profile_list_box,
            profile_popover,
            pause_btn,
            rail_btns,
            readout_in,
            readout_out,
            tele_lbl,
            bolt_btn,
            shield_btn,
            rumble_scale,
            rumble_val,
            speaker_scale,
            speaker_val,
            mute_btn,
            touch_sw,
            a2h_sw,
            sync_lbl,
            sync_ok,
            opt_mode,
            opt_mode_armed,
            opt_mode_seq,
            opt_hide,
            syncing_widgets,
            css_provider,
            last_data,
        };

        // Wire navigation buttons
        {
            let nav = on_open_page.clone();
            btn_controls.connect_clicked(move |_| nav("controls"));
        }
        {
            let nav = on_open_page.clone();
            btn_feel.connect_clicked(move |_| nav("feel"));
        }
        {
            let nav = on_open_page.clone();
            btn_test.connect_clicked(move |_| nav("test"));
        }
        {
            let nav = on_open_page.clone();
            btn_settings.connect_clicked(move |_| nav("settings"));
        }
        {
            let r = on_refresh.clone();
            btn_refresh.connect_clicked(move |_| r());
        }
        {
            let q = on_quit.clone();
            btn_quit.connect_clicked(move |_| q());
        }

        // Helper: commit mode with 0ms optimistic update + hardware-convergence lock (zero bounce-back!)
        let commit_mode: Rc<dyn Fn(&'static str)> = {
            let v = view.clone();
            let sock = socket.clone();
            let refresh = on_refresh.clone();
            Rc::new(move |next: &'static str| {
                let (online, cur_hide) = {
                    let d = v.last_data.borrow();
                    (d.online(), v.opt_hide.borrow().unwrap_or(d.hide_physical()))
                };
                if !online {
                    return;
                }
                let seq = v.opt_mode_seq.get().wrapping_add(1);
                v.opt_mode_seq.set(seq);
                v.opt_mode_armed.set(false);
                *v.opt_mode.borrow_mut() = Some(next.to_string());
                let should_hide = next != "direct" && !cur_hide;
                if should_hide {
                    *v.opt_hide.borrow_mut() = Some(true);
                }
                v.render_current();

                // Safety expiry after 3s if daemon never converges
                {
                    let v_exp = v.clone();
                    glib::timeout_add_local_once(Duration::from_millis(3000), move || {
                        if v_exp.opt_mode_seq.get() == seq {
                            v_exp.opt_mode_armed.set(false);
                            *v_exp.opt_mode.borrow_mut() = None;
                            *v_exp.opt_hide.borrow_mut() = None;
                            v_exp.render_current();
                        }
                    });
                }

                let v_done = v.clone();
                let refresh_done = refresh.clone();
                let sock2 = sock.clone();
                call_rpc_async(
                    sock.clone(),
                    "set_mode",
                    vec![json!(next), json!("auto")],
                    move |reply| {
                        if v_done.opt_mode_seq.get() != seq {
                            return;
                        }
                        if reply.get("status").and_then(|s| s.as_str()) == Some("error") {
                            v_done.opt_mode_armed.set(false);
                            *v_done.opt_mode.borrow_mut() = None;
                            *v_done.opt_hide.borrow_mut() = None;
                            v_done.render_current();
                            return;
                        }
                        if should_hide {
                            call_rpc_async(sock2, "set_hide_physical", vec![json!(true)], |_| {});
                        }
                        v_done.opt_mode_armed.set(true);
                        refresh_done();
                        let refresh_late = refresh_done.clone();
                        let v_late = v_done.clone();
                        glib::timeout_add_local_once(Duration::from_millis(220), move || {
                            if v_late.opt_mode_seq.get() == seq {
                                refresh_late();
                            }
                        });
                    },
                );
            })
        };

        // Wire right-side curved protocol rail clicks
        for (key, btn) in &view.rail_btns {
            let k = *key;
            let cm = commit_mode.clone();
            btn.connect_clicked(move |_| cm(k));
        }

        // Wire Dual-Orb click (cycles mode) + Hero scroll wheel (steps mode smoothly!)
        {
            let click = GestureClick::new();
            let v = view.clone();
            let cm = commit_mode.clone();
            click.connect_released(move |_, _, _, _| {
                let cur = v.active_mode_key();
                let idx = ARC_MODES.iter().position(|m| m.key == cur).unwrap_or(1);
                let next = ARC_MODES[(idx + 1) % ARC_MODES.len()].key;
                cm(next);
            });
            view.orb_area.add_controller(click);
        }
        {
            let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
            let v = view.clone();
            let cm = commit_mode.clone();
            let last_wheel = Rc::new(Cell::new(Instant::now() - Duration::from_secs(1)));
            scroll.connect_scroll(move |_, _dx, dy| {
                if dy.abs() < 0.01 {
                    return glib::Propagation::Proceed;
                }
                let now = Instant::now();
                if now.duration_since(last_wheel.get()) < Duration::from_millis(120) {
                    return glib::Propagation::Stop;
                }
                last_wheel.set(now);
                let cur = v.active_mode_key();
                let idx = ARC_MODES.iter().position(|m| m.key == cur).unwrap_or(1);
                let len = ARC_MODES.len();
                let next_idx = if dy > 0.0 {
                    (idx + 1) % len
                } else {
                    (idx + len - 1) % len
                };
                cm(ARC_MODES[next_idx].key);
                glib::Propagation::Stop
            });
            hero_overlay.add_controller(scroll);
        }

        // Wire Pause, Bolt (1000Hz OC), Shield (Hide Physical), Pulse, Chime, Mute
        {
            let v = view.clone();
            let sock = socket.clone();
            let refresh = on_refresh.clone();
            view.pause_btn.connect_clicked(move |_| {
                let next = !v.last_data.borrow().paused();
                let r = refresh.clone();
                call_rpc_async(sock.clone(), "set_paused", vec![json!(next)], move |_| r());
            });
        }
        {
            let v = view.clone();
            let sock = socket.clone();
            let refresh = on_refresh.clone();
            let nav = on_open_page.clone();
            view.bolt_btn.connect_clicked(move |_| {
                let (can, cur) = {
                    let d = v.last_data.borrow();
                    (d.oc_can_toggle(), d.oc_enabled())
                };
                if !can {
                    nav("settings");
                    return;
                }
                let r = refresh.clone();
                call_rpc_async(
                    sock.clone(),
                    "set_usb_polling",
                    vec![json!(!cur)],
                    move |_| {
                        r();
                    },
                );
            });
        }
        {
            let v = view.clone();
            let sock = socket.clone();
            let refresh = on_refresh.clone();
            view.shield_btn.connect_clicked(move |_| {
                let cur = v
                    .opt_hide
                    .borrow()
                    .unwrap_or_else(|| v.last_data.borrow().hide_physical());
                let next = !cur;
                *v.opt_hide.borrow_mut() = Some(next);
                v.render_current();
                let r = refresh.clone();
                call_rpc_async(
                    sock.clone(),
                    "set_hide_physical",
                    vec![json!(next)],
                    move |_| r(),
                );
            });
        }
        {
            let sock = socket.clone();
            pulse_btn.connect_clicked(move |_| {
                call_rpc_async(
                    sock.clone(),
                    "trigger_test",
                    vec![json!("haptics_both"), json!(600)],
                    |_| {},
                );
            });
        }
        {
            let sock = socket.clone();
            chime_btn.connect_clicked(move |_| {
                call_rpc_async(sock.clone(), "speaker_test", vec![json!(600)], |_| {});
            });
        }
        {
            let v = view.clone();
            let sock = socket.clone();
            let refresh = on_refresh.clone();
            view.mute_btn.connect_clicked(move |_| {
                let (muted, target) = {
                    let d = v.last_data.borrow();
                    (d.muted(), d.mute_target())
                };
                let r = refresh.clone();
                call_rpc_async(
                    sock.clone(),
                    "set_mic_mute",
                    vec![json!(!muted), target],
                    move |_| r(),
                );
            });
        }

        // Wire Rumble slider + scroll wheel
        {
            let v = view.clone();
            let sock = socket.clone();
            view.rumble_scale.connect_value_changed(move |sc| {
                let val = sc.value().round() as i64;
                v.rumble_val.set_text(&format!("{val}%"));
                if v.syncing_widgets.get() {
                    return;
                }
                call_rpc_async(sock.clone(), "set_rumble", vec![json!(val)], |_| {});
            });
            let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
            let sc_ref = view.rumble_scale.clone();
            scroll.connect_scroll(move |_, _, dy| {
                let next = (sc_ref.value() + if dy < 0.0 { 5.0 } else { -5.0 }).clamp(0.0, 100.0);
                sc_ref.set_value(next);
                glib::Propagation::Stop
            });
            rumble_row.add_controller(scroll);
        }

        // Wire Speaker slider + Auto toggle + scroll wheel
        {
            let v = view.clone();
            let sock = socket.clone();
            view.speaker_scale.connect_value_changed(move |sc| {
                let val = sc.value().round() as i64;
                if v.syncing_widgets.get() {
                    return;
                }
                v.speaker_val.set_label(&format!("{val}%"));
                call_rpc_async(sock.clone(), "set_speaker_volume", vec![json!(val)], |_| {});
            });
            let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
            let sc_ref = view.speaker_scale.clone();
            scroll.connect_scroll(move |_, _, dy| {
                let next = (sc_ref.value() + if dy < 0.0 { 5.0 } else { -5.0 }).clamp(0.0, 100.0);
                sc_ref.set_value(next);
                glib::Propagation::Stop
            });
            spk_row.add_controller(scroll);
        }
        {
            let v = view.clone();
            let sock = socket.clone();
            let refresh = on_refresh.clone();
            view.speaker_val.connect_clicked(move |_| {
                let (cur, pid) = {
                    let d = v.last_data.borrow();
                    (d.speaker_volume(), d.profile_id())
                };
                let r = refresh.clone();
                if cur >= 0 {
                    call_rpc_async(
                        sock.clone(),
                        "profile_patch",
                        vec![json!({"speaker_volume": -1}), json!(pid)],
                        move |_| r(),
                    );
                } else {
                    call_rpc_async(
                        sock.clone(),
                        "set_speaker_volume",
                        vec![json!(80)],
                        move |_| {
                            r();
                        },
                    );
                }
            });
        }

        // Wire Touchpad Mouse + A2H Haptics switches
        {
            let v = view.clone();
            let sock = socket.clone();
            let refresh = on_refresh.clone();
            view.touch_sw.connect_state_set(move |_, active| {
                if v.syncing_widgets.get() {
                    return glib::Propagation::Proceed;
                }
                let pid = v.last_data.borrow().profile_id();
                let mode = if active { "Mouse" } else { "Native" };
                let r = refresh.clone();
                call_rpc_async(
                    sock.clone(),
                    "profile_patch",
                    vec![json!({"touchpad": {"mode": mode}}), json!(pid)],
                    move |_| r(),
                );
                glib::Propagation::Proceed
            });
        }
        {
            let v = view.clone();
            let sock = socket.clone();
            let refresh = on_refresh.clone();
            view.a2h_sw.connect_state_set(move |_, active| {
                if v.syncing_widgets.get() {
                    return glib::Propagation::Proceed;
                }
                let pid = v.last_data.borrow().profile_id();
                let r = refresh.clone();
                call_rpc_async(
                    sock.clone(),
                    "profile_patch",
                    vec![json!({"audio_to_haptics": {"enabled": active}}), json!(pid)],
                    move |_| r(),
                );
                glib::Propagation::Proceed
            });
        }

        view
    }

    fn active_mode_key(&self) -> String {
        self.opt_mode
            .borrow()
            .clone()
            .unwrap_or_else(|| self.last_data.borrow().effective_mode().to_string())
    }

    pub fn update(&self, data: &AppData, socket: &Path, on_refresh: &Rc<dyn Fn()>) {
        // Check hardware convergence for optimistic overrides
        if self.opt_mode_armed.get()
            && self.opt_mode.borrow().as_deref() == Some(data.effective_mode())
        {
            self.opt_mode_armed.set(false);
            *self.opt_mode.borrow_mut() = None;
        }
        if self.opt_hide.borrow().as_ref() == Some(&data.hide_physical()) {
            *self.opt_hide.borrow_mut() = None;
        }

        // Preserve metadata (profiles, settings) if partial refresh omitted them
        {
            let mut slot = self.last_data.borrow_mut();
            let prev_profiles = slot.profiles.clone();
            let prev_settings = slot.settings.clone();
            *slot = data.clone();
            if slot.profiles.is_empty() {
                slot.profiles = prev_profiles;
            }
            if slot.settings.is_none() {
                slot.settings = prev_settings;
            }
        }

        // Rebuild profile popover items when list is present
        if !data.profiles.is_empty() {
            while let Some(child) = self.profile_list_box.first_child() {
                self.profile_list_box.remove(&child);
            }
            let cur_pid = data.profile_id();
            for (id, name, _is_global) in &data.profiles {
                let label = if name == "Global" {
                    "全局默认".to_string()
                } else {
                    name.clone()
                };
                let b = Button::with_label(&if *id == cur_pid {
                    format!("{label}  ✓")
                } else {
                    label
                });
                b.add_css_class("df-flat");
                b.set_halign(Align::Fill);
                let id_c = id.clone();
                let sock = socket.to_path_buf();
                let r = on_refresh.clone();
                let pop = self.profile_popover.clone();
                b.connect_clicked(move |_| {
                    pop.popdown();
                    let r2 = r.clone();
                    call_rpc_async(
                        sock.clone(),
                        "profile_select",
                        vec![json!(id_c)],
                        move |_| {
                            r2();
                        },
                    );
                });
                self.profile_list_box.append(&b);
            }
        }

        self.render_current();
    }

    pub fn render_current(&self) {
        let d = self.last_data.borrow();
        let online = d.online();
        let paused = d.paused();
        let mode_key = self
            .opt_mode
            .borrow()
            .clone()
            .unwrap_or_else(|| d.effective_mode().to_string());
        let hide_phys = self.opt_hide.borrow().unwrap_or(d.hide_physical());
        let m = mode_info(&mode_key);
        let en = d.english();
        let mode_color = if online && !paused {
            m.color_hex
        } else {
            "#6B7280"
        };

        // Live re-tint CSS glow & accent
        theme::apply_css(
            &self.css_provider,
            d.accent_preset(),
            d.surface_style(),
            d.ui_scale(),
            mode_color,
        );

        // Update Dual-Orb Cairo state & queue redraw
        {
            let mut os = self.orb_state.borrow_mut();
            os.online = online;
            os.edge = d.is_edge();
            os.paused = paused;
            os.mode = mode_key.clone();
            os.battery = d.battery();
        }
        self.orb_area.queue_draw();

        // Header profile dot & name
        self.profile_dot.set_markup(&format!(
            "<span foreground=\"{mode_color}\">{}</span>",
            if mode_key == "direct" { "◎" } else { "●" }
        ));
        let pname = d.profile_name();
        self.profile_lbl.set_text(if pname == "Global" {
            if en { "Global" } else { "全局默认" }
        } else {
            &pname
        });

        self.pause_btn.set_label(if paused { "▶" } else { "⏸" });
        if paused {
            self.pause_btn.add_css_class("df-on");
        } else {
            self.pause_btn.remove_css_class("df-on");
        }

        // Right-side curved protocol rail active highlight
        for (key, btn) in &self.rail_btns {
            btn.set_sensitive(online);
            if *key == mode_key {
                btn.add_css_class("df-rail-active");
            } else {
                btn.remove_css_class("df-rail-active");
            }
        }

        // Readout
        self.readout_in.set_text(if !online {
            if en {
                "No Controller"
            } else {
                "未连接手柄"
            }
        } else if d.is_edge() {
            "DualSense Edge"
        } else {
            "DualSense"
        });
        self.readout_out.set_text(if en { m.en } else { m.zh });

        // Telemetry + OC bolt + Hide Physical shield
        let tr_str = match d.transport() {
            "usb" => "USB",
            "bluetooth" => "BT",
            _ => "",
        };
        if online {
            let hz = d.hz();
            self.tele_lbl.set_markup(&format!(
                "<span foreground=\"#4B8BF5\">●</span> {tr_str} · {} Hz",
                if hz > 0 { hz.to_string() } else { "—".into() }
            ));
        } else {
            self.tele_lbl.set_text(if en {
                "Waiting USB / BT"
            } else {
                "等待 USB / 蓝牙"
            });
        }

        if d.oc_can_toggle() && d.oc_enabled() {
            self.bolt_btn.add_css_class("df-bolt-on");
        } else {
            self.bolt_btn.remove_css_class("df-bolt-on");
        }

        let shield_txt = if !hide_phys {
            if en {
                "🛡 Hide Physical"
            } else {
                "🛡 隐藏实体手柄"
            }
        } else if mode_key == "direct" {
            if en {
                "🛡 Hide Standby"
            } else {
                "🛡 隐藏待命"
            }
        } else if d.isolation_degraded() {
            if en {
                "🛡 Partial Hide"
            } else {
                "🛡 部分隐藏"
            }
        } else if en {
            "🛡 Physical Hidden"
        } else {
            "🛡 已隐藏实体手柄"
        };
        self.shield_btn.set_label(shield_txt);
        if hide_phys {
            self.shield_btn.add_css_class("df-shield-on");
        } else {
            self.shield_btn.remove_css_class("df-shield-on");
        }

        // Sync sliders & switches without firing recursive RPCs
        self.syncing_widgets.set(true);
        let r = d.rumble_percent();
        self.rumble_scale.set_value(r as f64);
        self.rumble_val.set_text(&format!("{r}%"));

        let spk = d.speaker_volume();
        self.speaker_scale
            .set_value(if spk < 0 { 50.0 } else { spk as f64 });
        self.speaker_val.set_label(&if spk < 0 {
            if en { "Auto".into() } else { "跟随".into() }
        } else {
            format!("{spk}%")
        });

        if d.muted() {
            self.mute_btn.add_css_class("df-warn");
        } else {
            self.mute_btn.remove_css_class("df-warn");
        }

        self.touch_sw.set_active(d.touchpad_mouse());
        self.a2h_sw.set_active(d.a2h_enabled());
        self.syncing_widgets.set(false);

        // Footer sync status
        if let Some(err) = &d.error {
            self.sync_ok.set_text("!");
            self.sync_lbl.set_text(err);
        } else if !online {
            self.sync_ok.set_text("•");
            self.sync_lbl.set_text(if en {
                "Waiting for controller"
            } else {
                "等待连接手柄"
            });
        } else if paused {
            self.sync_ok.set_text("Ⅱ");
            self.sync_lbl.set_text(if en {
                "Output paused"
            } else {
                "已暂停输出"
            });
        } else if let Some(w) = d.first_warning() {
            self.sync_ok.set_text("!");
            self.sync_lbl.set_text(&w);
        } else {
            self.sync_ok.set_text("✓");
            self.sync_lbl.set_text(if en { "Synced" } else { "已同步" });
        }
    }
}
