use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use dualflux_desktop::prefs;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, CssProvider, DrawingArea, EventControllerScroll,
    EventControllerScrollFlags, GestureClick, Grid, Label, MenuButton, Orientation, Popover, Scale,
    WindowHandle, glib,
};
use serde_json::{Value, json};

use crate::draw::{
    EmblemState, FeatureIconState, Led5State, build_feature_icon, build_led_5x7, build_led_mode_16,
    build_magnetic_emblem,
};
use crate::model::{ARC_MODES, AppData, call_rpc_async, mode_info};
use crate::theme;

#[derive(Clone, Copy, Debug)]
struct KeycapSpec {
    action: &'static str,
    label_zh: &'static str,
    label_en: &'static str,
    page: Option<&'static str>,
    nav_only: bool,
}

fn keycaps_for_mode(mode: &str) -> [KeycapSpec; 4] {
    match mode {
        "direct" => [
            KeycapSpec {
                action: "trig",
                label_zh: "扳机阻力",
                label_en: "Triggers",
                page: Some("trig"),
                nav_only: false,
            },
            KeycapSpec {
                action: "a2h",
                label_zh: "音频触觉",
                label_en: "Haptics",
                page: Some("a2h"),
                nav_only: false,
            },
            KeycapSpec {
                action: "gyro",
                label_zh: "体感陀螺",
                label_en: "Gyro Aim",
                page: Some("gyro"),
                nav_only: false,
            },
            KeycapSpec {
                action: "led",
                label_zh: "灯条光效",
                label_en: "Lightbar",
                page: Some("led"),
                nav_only: false,
            },
        ],
        "xbox360" => [
            KeycapSpec {
                action: "gyro",
                label_zh: "体感陀螺",
                label_en: "Gyro Aim",
                page: Some("gyro"),
                nav_only: false,
            },
            KeycapSpec {
                action: "trig",
                label_zh: "扳机阻力",
                label_en: "Triggers",
                page: Some("trig"),
                nav_only: false,
            },
            KeycapSpec {
                action: "a2h",
                label_zh: "音频触觉",
                label_en: "Haptics",
                page: Some("a2h"),
                nav_only: false,
            },
            KeycapSpec {
                action: "map",
                label_zh: "按键映射",
                label_en: "Mapping",
                page: Some("map"),
                nav_only: true,
            },
        ],
        "keyboard" => [
            KeycapSpec {
                action: "touch",
                label_zh: "触控鼠标",
                label_en: "Touchpad",
                page: Some("touch"),
                nav_only: false,
            },
            KeycapSpec {
                action: "gyro",
                label_zh: "体感陀螺",
                label_en: "Gyro Aim",
                page: Some("gyro"),
                nav_only: false,
            },
            KeycapSpec {
                action: "map",
                label_zh: "按键映射",
                label_en: "Mapping",
                page: Some("map"),
                nav_only: true,
            },
            KeycapSpec {
                action: "paused",
                label_zh: "暂停映射",
                label_en: "Pause",
                page: None,
                nav_only: false,
            },
        ],
        "ds4" => [
            KeycapSpec {
                action: "touch",
                label_zh: "触控鼠标",
                label_en: "Touchpad",
                page: Some("touch"),
                nav_only: false,
            },
            KeycapSpec {
                action: "gyro",
                label_zh: "体感陀螺",
                label_en: "Gyro Aim",
                page: Some("gyro"),
                nav_only: false,
            },
            KeycapSpec {
                action: "a2h",
                label_zh: "音频触觉",
                label_en: "Haptics",
                page: Some("a2h"),
                nav_only: false,
            },
            KeycapSpec {
                action: "map",
                label_zh: "按键映射",
                label_en: "Mapping",
                page: Some("map"),
                nav_only: true,
            },
        ],
        _ => [
            KeycapSpec {
                action: "trig",
                label_zh: "扳机阻力",
                label_en: "Triggers",
                page: Some("trig"),
                nav_only: false,
            },
            KeycapSpec {
                action: "a2h",
                label_zh: "音频触觉",
                label_en: "Haptics",
                page: Some("a2h"),
                nav_only: false,
            },
            KeycapSpec {
                action: "touch",
                label_zh: "触控鼠标",
                label_en: "Touchpad",
                page: Some("touch"),
                nav_only: false,
            },
            KeycapSpec {
                action: "map",
                label_zh: "按键映射",
                label_en: "Mapping",
                page: Some("map"),
                nav_only: true,
            },
        ],
    }
}

#[derive(Clone)]
struct KeycapWidgets {
    frame: GtkBox,
    icon_state: Rc<RefCell<FeatureIconState>>,
    icon_area: DrawingArea,
    title_lbl: Label,
    sub_lbl: Label,
    spec: Rc<RefCell<KeycapSpec>>,
}

#[derive(Clone, Debug)]
struct ToggleMemory {
    lightbar: Value,
    touchpad: String,
    gyro: Option<String>,
    triggers: Value,
}

impl Default for ToggleMemory {
    fn default() -> Self {
        Self {
            lightbar: json!("Blue"),
            touchpad: "Mouse".to_string(),
            gyro: None,
            triggers: json!({
                "sync": true,
                "left": {"Feedback": {"start_pos": 3, "force": 5}},
                "right": {"Feedback": {"start_pos": 3, "force": 5}}
            }),
        }
    }
}

impl ToggleMemory {
    fn record(&mut self, data: &AppData) {
        if let Some(lm) = data.profile.as_ref().and_then(|p| p.get("lightbar_mode"))
            && lm.as_str() != Some("Off")
        {
            self.lightbar = lm.clone();
        }
        if let Some(tm) = data.touchpad_mode()
            && tm != "Native"
        {
            self.touchpad = tm.to_string();
        }
        if let Some(gm) = data.gyro_mode()
            && gm != "Off"
        {
            self.gyro = Some(gm.to_string());
        }
        if let Some(at) = data
            .profile
            .as_ref()
            .and_then(|p| p.get("adaptive_triggers"))
            && (at.get("left").is_some_and(|v| v.as_str() != Some("Off"))
                || at.get("right").is_some_and(|v| v.as_str() != Some("Off")))
        {
            self.triggers = at.clone();
        }
    }
}

#[derive(Clone)]
pub struct PrimaryView {
    pub root: GtkBox,
    emblem_state: Rc<RefCell<EmblemState>>,
    emblem_area: DrawingArea,
    mode_led_area: DrawingArea,
    profile_lbl: Label,
    profile_list_box: GtkBox,
    profile_popover: Popover,
    batt_lbl: Label,
    led_txt_lbl: Label,
    mode_popover: Popover,
    mode_pop_btns: Vec<(&'static str, Button)>,
    hero_dev_lbl: Label,
    hero_eyebrow_lbl: Label,
    hero_code_lbl: Label,
    proto_dots: Vec<(&'static str, Button)>,
    // Universal Bento Tiles
    tile_top: Button,
    tile_top_head: Label,
    tile_top_dot: Label,
    tile_top_lbl: Label,
    tile_top_led_st: Rc<RefCell<Led5State>>,
    tile_top_led: DrawingArea,
    tile_bot: GtkBox,
    tile_bot_head: Label,
    tile_bot_lbl: Label,
    tile_bot_led_st: Rc<RefCell<Led5State>>,
    tile_bot_led: DrawingArea,
    // Sliders
    rumble_scale: Scale,
    rumble_val: Label,
    speaker_scale: Scale,
    speaker_val: Button,
    // Option F 2×2 Architectural Micro-Tiles
    keycaps: Vec<KeycapWidgets>,
    // Optimistic convergence state
    opt_mode: Rc<RefCell<Option<String>>>,
    opt_mode_armed: Rc<Cell<bool>>,
    opt_mode_seq: Rc<Cell<u64>>,
    opt_hide: Rc<RefCell<Option<bool>>>,
    prev_online: Rc<Cell<bool>>,
    syncing_widgets: Rc<Cell<bool>>,
    css_provider: CssProvider,
    last_data: Rc<RefCell<AppData>>,
    toggle_mem: Rc<RefCell<ToggleMemory>>,
}

impl PrimaryView {
    pub fn build(
        socket: PathBuf,
        css_provider: CssProvider,
        on_open_page: Rc<dyn Fn(&'static str)>,
        on_refresh: Rc<dyn Fn()>,
        _on_close: Rc<dyn Fn()>,
        _on_quit: Rc<dyn Fn()>,
    ) -> Self {
        let root = GtkBox::new(Orientation::Vertical, 10);
        root.add_css_class("df-shell");
        root.set_hexpand(true);
        root.set_vexpand(true);

        let last_data: Rc<RefCell<AppData>> = Rc::new(RefCell::new(AppData::default()));
        let toggle_mem: Rc<RefCell<ToggleMemory>> = Rc::new(RefCell::new(ToggleMemory::default()));
        let emblem_state = Rc::new(RefCell::new(EmblemState {
            light_theme: prefs::load_prefs().light_theme,
            ..Default::default()
        }));
        let opt_mode: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let opt_mode_armed = Rc::new(Cell::new(false));
        let opt_mode_seq = Rc::new(Cell::new(0u64));
        let opt_hide: Rc<RefCell<Option<bool>>> = Rc::new(RefCell::new(None));
        let prev_online = Rc::new(Cell::new(false));
        let syncing_widgets = Rc::new(Cell::new(false));

        // ============================================================
        // Zone 1: Symmetric Top Header (30px)
        // [ ● 全局默认 ▾ ]          [ 🔋 94% · USB ] [ ● 灯条 ] [ ⚙ ]
        // ============================================================
        let top_handle = WindowHandle::new();
        let topbar = GtkBox::new(Orientation::Horizontal, 6);
        topbar.set_valign(Align::Center);

        let profile_popover = Popover::new();
        let profile_list_box = GtkBox::new(Orientation::Vertical, 2);
        profile_list_box.set_size_request(164, -1);
        profile_popover.set_child(Some(&profile_list_box));

        let profile_btn = MenuButton::new();
        profile_btn.add_css_class("df-pill-btn");
        profile_btn.set_popover(Some(&profile_popover));
        let pb_row = GtkBox::new(Orientation::Horizontal, 5);
        let p_dot = Label::new(Some("●"));
        p_dot.add_css_class("df-sig-dot");
        let profile_lbl = Label::new(Some("全局默认"));
        profile_lbl.add_css_class("df-profile-name");
        profile_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        profile_lbl.set_max_width_chars(8);
        let p_chev = Label::new(Some("▾"));
        p_chev.add_css_class("df-muted");
        pb_row.append(&p_dot);
        pb_row.append(&profile_lbl);
        pb_row.append(&p_chev);
        profile_btn.set_child(Some(&pb_row));

        let spacer = GtkBox::new(Orientation::Horizontal, 0);
        spacer.set_hexpand(true);

        let batt_btn = Button::new();
        batt_btn.add_css_class("df-batt-chip");
        batt_btn.set_tooltip_text(Some("电量与硬件自检"));
        let batt_lbl = Label::new(Some("-- · OFF"));
        batt_btn.set_child(Some(&batt_lbl));
        {
            let open = on_open_page.clone();
            batt_btn.connect_clicked(move |_| open("test"));
        }

        let led_btn = Button::new();
        led_btn.add_css_class("df-led-pill");
        led_btn.set_tooltip_text(Some("灯条色彩与亮度"));
        let led_row = GtkBox::new(Orientation::Horizontal, 5);
        let led_dot = Label::new(Some("●"));
        led_dot.add_css_class("df-led-dot");
        let led_txt_lbl = Label::new(Some("灯条"));
        led_row.append(&led_dot);
        led_row.append(&led_txt_lbl);
        led_btn.set_child(Some(&led_row));
        {
            let open = on_open_page.clone();
            led_btn.connect_clicked(move |_| open("led"));
        }

        let set_btn = Button::with_label("⚙");
        set_btn.add_css_class("df-icbtn");
        set_btn.set_tooltip_text(Some("软件设置与轮盘"));
        {
            let open = on_open_page.clone();
            set_btn.connect_clicked(move |_| open("settings"));
        }

        topbar.append(&profile_btn);
        topbar.append(&spacer);
        topbar.append(&batt_btn);
        topbar.append(&led_btn);
        topbar.append(&set_btn);
        top_handle.set_child(Some(&topbar));
        root.append(&top_handle);

        // ============================================================
        // Zone 2: Symmetric 1fr : 1fr Bento Grid (138px)
        // Left Hero (Dotted, 24-tick Emblem #5, 5 dots, 16px LED Mode)
        // Right Stack (隐藏实体 ON / 手柄静麦 LIVE  +  高频轮询 1KHZ ›)
        // ============================================================
        let bento = Grid::new();
        bento.set_column_spacing(8);
        bento.set_row_spacing(8);
        bento.set_column_homogeneous(true);
        bento.set_row_homogeneous(true);
        bento.set_size_request(-1, 138);

        let hero = GtkBox::new(Orientation::Vertical, 0);
        hero.add_css_class("df-hero-card");
        hero.set_hexpand(true);
        hero.set_vexpand(true);
        hero.set_tooltip_text(Some("点击切换模式 · 滚轮快速步进"));

        let mode_popover = Popover::new();
        mode_popover.set_parent(&hero);
        let mode_list = GtkBox::new(Orientation::Vertical, 2);
        mode_list.set_size_request(196, -1);
        let mut mode_pop_btns = Vec::new();
        for m in ARC_MODES {
            let b = Button::new();
            let r = GtkBox::new(Orientation::Horizontal, 8);
            let l = Label::new(Some(m.zh));
            l.set_halign(Align::Start);
            l.set_hexpand(true);
            let c = Label::new(Some(m.code));
            c.add_css_class("df-muted");
            r.append(&l);
            r.append(&c);
            b.set_child(Some(&r));
            mode_list.append(&b);
            mode_pop_btns.push((m.key, b));
        }
        mode_popover.set_child(Some(&mode_list));

        let hero_top = GtkBox::new(Orientation::Horizontal, 6);
        hero_top.set_valign(Align::Start);
        let emblem_area = build_magnetic_emblem(emblem_state.clone(), 44);
        let hero_meta = GtkBox::new(Orientation::Vertical, 7);
        hero_meta.set_hexpand(true);
        hero_meta.set_halign(Align::End);
        hero_meta.set_valign(Align::Start);
        let hero_dev_lbl = Label::new(Some("DUALSENSE"));
        hero_dev_lbl.add_css_class("df-hero-dev");
        hero_dev_lbl.set_halign(Align::End);
        let dots_row = GtkBox::new(Orientation::Horizontal, 4);
        dots_row.set_halign(Align::End);
        let mut proto_dots = Vec::new();
        for m in ARC_MODES {
            let d = Button::new();
            d.add_css_class("df-pdot");
            d.set_tooltip_text(Some(m.zh));
            dots_row.append(&d);
            proto_dots.push((m.key, d));
        }
        hero_meta.append(&hero_dev_lbl);
        hero_meta.append(&dots_row);
        hero_top.append(&emblem_area);
        hero_top.append(&hero_meta);

        let hero_vsp = GtkBox::new(Orientation::Vertical, 0);
        hero_vsp.set_vexpand(true);

        let hero_bot = GtkBox::new(Orientation::Vertical, 3);
        let hero_eyebrow_lbl = Label::new(Some("MODE · 滚轮/点击"));
        hero_eyebrow_lbl.add_css_class("df-hero-eyebrow");
        hero_eyebrow_lbl.set_halign(Align::Start);
        let mode_line = GtkBox::new(Orientation::Horizontal, 4);
        mode_line.set_valign(Align::Center);
        let mode_sig_dot = Label::new(Some("●"));
        mode_sig_dot.add_css_class("df-sig-dot");
        let mode_led_area = build_led_mode_16(emblem_state.clone(), 1.06);
        let ml_sp = GtkBox::new(Orientation::Horizontal, 0);
        ml_sp.set_hexpand(true);
        let hero_code_lbl = Label::new(Some("DS5 ▾"));
        hero_code_lbl.add_css_class("df-hero-code");
        mode_line.append(&mode_sig_dot);
        mode_line.append(&mode_led_area);
        mode_line.append(&ml_sp);
        mode_line.append(&hero_code_lbl);
        hero_bot.append(&hero_eyebrow_lbl);
        hero_bot.append(&mode_line);

        hero.append(&hero_top);
        hero.append(&hero_vsp);
        hero.append(&hero_bot);
        bento.attach(&hero, 0, 0, 1, 2);

        // Top-Right Universal Tile (Hide Physical / Mic Mute in Direct)
        let tile_top = Button::new();
        tile_top.add_css_class("df-btile");
        tile_top.set_hexpand(true);
        tile_top.set_vexpand(true);
        let tt_col = GtkBox::new(Orientation::Vertical, 4);
        tt_col.set_vexpand(true);
        let tt_head_row = GtkBox::new(Orientation::Horizontal, 4);
        let tile_top_head = Label::new(Some("HIDE"));
        tile_top_head.add_css_class("df-btile-head");
        tile_top_head.set_halign(Align::Start);
        tile_top_head.set_hexpand(true);
        let tile_top_dot = Label::new(Some("●"));
        tile_top_dot.add_css_class("df-sig-dot");
        tt_head_row.append(&tile_top_head);
        tt_head_row.append(&tile_top_dot);
        let tt_sp = GtkBox::new(Orientation::Vertical, 0);
        tt_sp.set_vexpand(true);
        let tt_main = GtkBox::new(Orientation::Horizontal, 6);
        tt_main.set_valign(Align::Center);
        let tile_top_lbl = Label::new(Some("隐藏实体"));
        tile_top_lbl.add_css_class("df-btile-label");
        tile_top_lbl.set_halign(Align::Start);
        tile_top_lbl.set_hexpand(true);
        let tile_top_led_st = Rc::new(RefCell::new(Led5State {
            text: "OFF".into(),
            tinted: false,
            rgb: (0.557, 0.663, 0.941),
            light_theme: prefs::load_prefs().light_theme,
        }));
        let tile_top_led = build_led_5x7(tile_top_led_st.clone(), 1.9, 4);
        tt_main.append(&tile_top_lbl);
        tt_main.append(&tile_top_led);
        tt_col.append(&tt_head_row);
        tt_col.append(&tt_sp);
        tt_col.append(&tt_main);
        tile_top.set_child(Some(&tt_col));
        bento.attach(&tile_top, 1, 0, 1, 1);

        // Bottom-Right Universal Tile (1000Hz Polling + › to diagnostics/test)
        let tile_bot = GtkBox::new(Orientation::Vertical, 4);
        tile_bot.add_css_class("df-btile");
        tile_bot.set_hexpand(true);
        tile_bot.set_vexpand(true);
        let tb_head_row = GtkBox::new(Orientation::Horizontal, 4);
        let tile_bot_head = Label::new(Some("⚡ POLL"));
        tile_bot_head.add_css_class("df-btile-head");
        tile_bot_head.set_halign(Align::Start);
        tile_bot_head.set_hexpand(true);
        let tb_chev = Button::with_label("›");
        tb_chev.add_css_class("df-chev-circ");
        tb_chev.set_tooltip_text(Some("打开 1000Hz 与硬件自检"));
        {
            let open = on_open_page.clone();
            tb_chev.connect_clicked(move |_| open("test"));
        }
        tb_head_row.append(&tile_bot_head);
        tb_head_row.append(&tb_chev);
        let tb_sp = GtkBox::new(Orientation::Vertical, 0);
        tb_sp.set_vexpand(true);
        let tb_main = GtkBox::new(Orientation::Horizontal, 6);
        tb_main.set_valign(Align::Center);
        let tile_bot_lbl = Label::new(Some("高频轮询"));
        tile_bot_lbl.add_css_class("df-btile-label");
        tile_bot_lbl.set_halign(Align::Start);
        tile_bot_lbl.set_hexpand(true);
        let tile_bot_led_st = Rc::new(RefCell::new(Led5State {
            text: "----".into(),
            tinted: false,
            rgb: (0.557, 0.663, 0.941),
            light_theme: prefs::load_prefs().light_theme,
        }));
        let tile_bot_led = build_led_5x7(tile_bot_led_st.clone(), 1.85, 4);
        tb_main.append(&tile_bot_lbl);
        tb_main.append(&tile_bot_led);
        tile_bot.append(&tb_head_row);
        tile_bot.append(&tb_sp);
        tile_bot.append(&tb_main);
        bento.attach(&tile_bot, 1, 1, 1, 1);

        root.append(&bento);

        // ============================================================
        // Zone 3: Framed Dual-Slider Card (68px)
        // ============================================================
        let slider_card = GtkBox::new(Orientation::Vertical, 4);
        slider_card.add_css_class("df-slider-card");

        let r_row = GtkBox::new(Orientation::Horizontal, 6);
        r_row.set_valign(Align::Center);
        let r_ic = Button::with_label("∿");
        r_ic.add_css_class("df-flat");
        r_ic.set_tooltip_text(Some("静音 / 恢复震动"));
        let rumble_scale = crate::ui::make_linear_scale(0.0, 100.0, 5.0, 100.0);
        rumble_scale.add_css_class("df-pill-scale");
        let rumble_val = Label::new(Some("100%"));
        rumble_val.add_css_class("df-slider-val");
        rumble_val.set_width_chars(4);
        rumble_val.set_xalign(1.0);
        r_row.append(&r_ic);
        r_row.append(&rumble_scale);
        r_row.append(&rumble_val);

        let sl_sep = GtkBox::new(Orientation::Horizontal, 0);
        sl_sep.add_css_class("df-sl-sep");

        let s_row = GtkBox::new(Orientation::Horizontal, 6);
        s_row.set_valign(Align::Center);
        let s_ic = Button::with_label("♪");
        s_ic.add_css_class("df-flat");
        s_ic.set_tooltip_text(Some("扬声器试音"));
        let speaker_scale = crate::ui::make_linear_scale(0.0, 100.0, 5.0, 50.0);
        speaker_scale.add_css_class("df-pill-scale");
        let speaker_val = Button::with_label("自动");
        speaker_val.add_css_class("df-flat");
        speaker_val.set_tooltip_text(Some("点击切换自动跟随系统音量"));
        s_row.append(&s_ic);
        s_row.append(&speaker_scale);
        s_row.append(&speaker_val);

        slider_card.append(&r_row);
        slider_card.append(&sl_sep);
        slider_card.append(&s_row);
        root.append(&slider_card);

        // ============================================================
        // Zone 4: Option F — Nothing OS 3.0 2×2 Architectural Micro-Tiles + Cairo Vector Badges
        // ============================================================
        let key_grid = Grid::new();
        key_grid.set_column_spacing(7);
        key_grid.set_row_spacing(7);
        key_grid.set_column_homogeneous(true);
        key_grid.set_row_homogeneous(true);
        let init_light = prefs::load_prefs().light_theme;
        let init_specs = keycaps_for_mode("virtual_ds5");
        let mut keycaps = Vec::with_capacity(4);
        for (i, sp) in init_specs.into_iter().enumerate() {
            let frame = GtkBox::new(Orientation::Horizontal, 8);
            frame.add_css_class("df-ftile");
            frame.set_hexpand(true);
            frame.set_valign(Align::Center);

            let badge = GtkBox::new(Orientation::Horizontal, 0);
            badge.add_css_class("df-ftile-badge");
            badge.set_halign(Align::Center);
            badge.set_valign(Align::Center);
            let icon_state = Rc::new(RefCell::new(FeatureIconState {
                action: sp.action,
                active: false,
                nav_only: sp.nav_only,
                light_theme: init_light,
            }));
            let icon_area = build_feature_icon(icon_state.clone(), 16);
            icon_area.set_halign(Align::Center);
            icon_area.set_valign(Align::Center);
            icon_area.set_hexpand(true);
            icon_area.set_vexpand(true);
            badge.append(&icon_area);

            let body = GtkBox::new(Orientation::Horizontal, 6);
            body.set_hexpand(true);
            body.set_valign(Align::Center);

            let title_lbl = Label::new(Some(sp.label_zh));
            title_lbl.add_css_class("df-ftile-lbl");
            title_lbl.set_halign(Align::Start);
            title_lbl.set_hexpand(true);
            title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);

            let meta_row = GtkBox::new(Orientation::Horizontal, 5);
            meta_row.set_valign(Align::Center);
            let sub_lbl = Label::new(Some("OFF"));
            sub_lbl.add_css_class("df-ftile-sub");
            let dot = GtkBox::new(Orientation::Horizontal, 0);
            dot.add_css_class("df-ftile-dot");
            dot.set_valign(Align::Center);
            meta_row.append(&sub_lbl);
            meta_row.append(&dot);

            body.append(&title_lbl);
            body.append(&meta_row);

            frame.append(&badge);
            frame.append(&body);
            key_grid.attach(&frame, (i % 2) as i32, (i / 2) as i32, 1, 1);

            let spec_cell = Rc::new(RefCell::new(sp));
            // Left click on icon badge -> quick toggle (or open subpage if nav_only);
            // Left click on title/meta -> open dedicated 1-to-1 subpage;
            // Right click anywhere on tile -> open dedicated 1-to-1 subpage!
            {
                let sc = spec_cell.clone();
                let open = on_open_page.clone();
                let sock = socket.clone();
                let ld = last_data.clone();
                let tm = toggle_mem.clone();
                let r = on_refresh.clone();
                let badge_click = GestureClick::new();
                badge_click.connect_released(move |g, _, _, _| {
                    g.set_state(gtk4::EventSequenceState::Claimed);
                    let cur = *sc.borrow();
                    if cur.nav_only {
                        if let Some(p) = cur.page {
                            open(p);
                        }
                    } else {
                        dispatch_keycap_toggle(cur.action, &ld.borrow(), &tm.borrow(), &sock, &r);
                    }
                });
                badge.add_controller(badge_click);
            }
            {
                let sc = spec_cell.clone();
                let open = on_open_page.clone();
                let sock = socket.clone();
                let ld = last_data.clone();
                let tm = toggle_mem.clone();
                let r = on_refresh.clone();
                let body_click = GestureClick::new();
                body_click.connect_released(move |_, _, _, _| {
                    let cur = *sc.borrow();
                    if let Some(p) = cur.page {
                        open(p);
                    } else {
                        dispatch_keycap_toggle(cur.action, &ld.borrow(), &tm.borrow(), &sock, &r);
                    }
                });
                body.add_controller(body_click);
            }
            {
                let sc = spec_cell.clone();
                let open = on_open_page.clone();
                let rc = GestureClick::new();
                rc.set_button(3);
                rc.connect_released(move |_, _, _, _| {
                    if let Some(p) = sc.borrow().page {
                        open(p);
                    }
                });
                frame.add_controller(rc);
            }

            keycaps.push(KeycapWidgets {
                frame,
                icon_state,
                icon_area,
                title_lbl,
                sub_lbl,
                spec: spec_cell,
            });
        }
        root.append(&key_grid);

        let view = Self {
            root,
            emblem_state,
            emblem_area,
            mode_led_area,
            profile_lbl,
            profile_list_box,
            profile_popover,
            batt_lbl,
            led_txt_lbl,
            mode_popover,
            mode_pop_btns,
            hero_dev_lbl,
            hero_eyebrow_lbl,
            hero_code_lbl,
            proto_dots,
            tile_top,
            tile_top_head,
            tile_top_dot,
            tile_top_lbl,
            tile_top_led_st,
            tile_top_led,
            tile_bot,
            tile_bot_head,
            tile_bot_lbl,
            tile_bot_led_st,
            tile_bot_led,
            rumble_scale,
            rumble_val,
            speaker_scale,
            speaker_val,
            keycaps,
            opt_mode,
            opt_mode_armed,
            opt_mode_seq,
            opt_hide,
            prev_online,
            syncing_widgets,
            css_provider,
            last_data,
            toggle_mem,
        };

        // ============================================================
        // Interactions: Mode Switch (Popover, Dots, Emblem Click, Scroll Wheel)
        // ============================================================
        let switch_mode: Rc<dyn Fn(&'static str)> = {
            let v = view.clone();
            let sock = socket.clone();
            let r = on_refresh.clone();
            Rc::new(move |mode_key: &'static str| {
                v.mode_popover.popdown();
                let seq = v.opt_mode_seq.get().wrapping_add(1);
                v.opt_mode_seq.set(seq);
                *v.opt_mode.borrow_mut() = Some(mode_key.to_string());
                v.opt_mode_armed.set(false);
                v.emblem_state.borrow_mut().trigger_mode_switch(mode_key);
                v.emblem_area.queue_draw();
                v.mode_led_area.queue_draw();
                v.apply_mode_visuals(mode_key);

                let v2 = v.clone();
                let r2 = r.clone();
                call_rpc_async(
                    sock.clone(),
                    "set_mode",
                    vec![json!(mode_key), json!("auto")],
                    move |_| {
                        if v2.opt_mode_seq.get() == seq {
                            v2.opt_mode_armed.set(true);
                        }
                        let v3 = v2.clone();
                        glib::timeout_add_local_once(Duration::from_millis(2500), move || {
                            if v3.opt_mode_seq.get() == seq {
                                *v3.opt_mode.borrow_mut() = None;
                                v3.opt_mode_armed.set(false);
                            }
                        });
                        r2();
                    },
                );
            })
        };

        for (key, btn) in &view.mode_pop_btns {
            let k = *key;
            let sw = switch_mode.clone();
            btn.connect_clicked(move |_| sw(k));
        }
        for (key, dot) in &view.proto_dots {
            let k = *key;
            let sw = switch_mode.clone();
            dot.connect_clicked(move |_| sw(k));
        }

        // Click on Hero opens 5-mode Popover
        {
            let pop = view.mode_popover.clone();
            let click = GestureClick::new();
            click.connect_released(move |_, _, _, _| {
                pop.popup();
            });
            hero.add_controller(click);
        }

        // Scroll wheel on Hero cycles modes smoothly
        {
            let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
            let v = view.clone();
            let sw = switch_mode.clone();
            let last_wheel = Rc::new(Cell::new(Instant::now() - Duration::from_secs(1)));
            scroll.connect_scroll(move |_, _dx, dy| {
                if last_wheel.get().elapsed() < Duration::from_millis(180) {
                    return glib::Propagation::Stop;
                }
                let step: isize = if dy > 0.05 {
                    1
                } else if dy < -0.05 {
                    -1
                } else {
                    return glib::Propagation::Proceed;
                };
                last_wheel.set(Instant::now());
                let cur = v.emblem_state.borrow().mode.clone();
                let idx = ARC_MODES.iter().position(|m| m.key == cur).unwrap_or(1) as isize;
                let next = (idx + step).rem_euclid(ARC_MODES.len() as isize) as usize;
                sw(ARC_MODES[next].key);
                glib::Propagation::Stop
            });
            hero.add_controller(scroll);
        }

        // Top-Right Universal Tile click (Hide Physical / Mic Mute in Direct)
        {
            let v = view.clone();
            let sock = socket.clone();
            let r = on_refresh.clone();
            view.tile_top.connect_clicked(move |_| {
                let d = v.last_data.borrow().clone();
                let cur_mode = v
                    .opt_mode
                    .borrow()
                    .clone()
                    .unwrap_or_else(|| d.effective_mode().to_string());
                let r2 = r.clone();
                if cur_mode == "direct" {
                    let next = !d.muted();
                    let tgt = d.mute_target();
                    call_rpc_async(
                        sock.clone(),
                        "set_mic_mute",
                        vec![json!(next), tgt],
                        move |_| r2(),
                    );
                } else {
                    let cur = v.opt_hide.borrow().unwrap_or_else(|| d.hide_physical());
                    let next = !cur;
                    *v.opt_hide.borrow_mut() = Some(next);
                    let v2 = v.clone();
                    call_rpc_async(
                        sock.clone(),
                        "set_hide_physical",
                        vec![json!(next)],
                        move |_| {
                            *v2.opt_hide.borrow_mut() = None;
                            r2();
                        },
                    );
                }
            });
        }

        // Bottom-Right Universal Tile click (1000Hz USB Polling OC toggle)
        {
            let v = view.clone();
            let sock = socket.clone();
            let r = on_refresh.clone();
            let open = on_open_page.clone();
            let click = GestureClick::new();
            click.connect_released(move |_, _, _, _| {
                let d = v.last_data.borrow().clone();
                if !d.oc_can_toggle() {
                    open("test");
                    return;
                }
                let next = !d.oc_enabled();
                let r2 = r.clone();
                call_rpc_async(
                    sock.clone(),
                    "set_usb_polling",
                    vec![json!(next)],
                    move |_| r2(),
                );
            });
            view.tile_bot.add_controller(click);
        }

        // Rumble mute & slider
        {
            let v = view.clone();
            let sock = socket.clone();
            let r = on_refresh.clone();
            let prev = Rc::new(Cell::new(100u64));
            r_ic.connect_clicked(move |_| {
                let cur = v.last_data.borrow().rumble_percent();
                let next = if cur == 0 {
                    prev.get().max(25)
                } else {
                    prev.set(cur);
                    0
                };
                let r2 = r.clone();
                call_rpc_async(sock.clone(), "set_rumble", vec![json!(next)], move |_| r2());
            });
        }
        {
            let sock = socket.clone();
            let lbl = view.rumble_val.clone();
            let guard = view.syncing_widgets.clone();
            let timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));
            view.rumble_scale.connect_value_changed(move |sc| {
                let val = sc.value().round() as u64;
                lbl.set_text(&format!("{val}%"));
                if guard.get() {
                    return;
                }
                if let Some(id) = timer.borrow_mut().take() {
                    id.remove();
                }
                let s2 = sock.clone();
                let t2 = timer.clone();
                let id = glib::timeout_add_local_once(Duration::from_millis(60), move || {
                    t2.borrow_mut().take();
                    call_rpc_async(s2, "set_rumble", vec![json!(val)], |_| {});
                });
                *timer.borrow_mut() = Some(id);
            });
        }

        // Speaker chime, auto toggle & slider
        {
            let sock = socket.clone();
            s_ic.connect_clicked(move |_| {
                call_rpc_async(sock.clone(), "speaker_test", vec![json!(500)], |_| {});
            });
        }
        {
            let v = view.clone();
            let sock = socket.clone();
            let r = on_refresh.clone();
            view.speaker_val.connect_clicked(move |_| {
                let d = v.last_data.borrow().clone();
                let next = if d.speaker_volume() < 0 { 50 } else { -1 };
                let r2 = r.clone();
                call_rpc_async(
                    sock.clone(),
                    "profile_patch",
                    vec![json!({"speaker_volume": next}), json!(d.profile_id())],
                    move |_| r2(),
                );
            });
        }
        {
            let sock = socket.clone();
            let btn = view.speaker_val.clone();
            let guard = view.syncing_widgets.clone();
            let timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));
            view.speaker_scale.connect_value_changed(move |sc| {
                let val = sc.value().round() as i64;
                btn.set_label(&format!("{val}%"));
                btn.remove_css_class("df-auto-on");
                if guard.get() {
                    return;
                }
                if let Some(id) = timer.borrow_mut().take() {
                    id.remove();
                }
                let s2 = sock.clone();
                let t2 = timer.clone();
                let id = glib::timeout_add_local_once(Duration::from_millis(60), move || {
                    t2.borrow_mut().take();
                    call_rpc_async(s2, "set_speaker_volume", vec![json!(val)], |_| {});
                });
                *timer.borrow_mut() = Some(id);
            });
        }

        view
    }

    fn apply_mode_visuals(&self, mode_key: &str) {
        let m = mode_info(mode_key);
        let d = self.last_data.borrow().clone();
        let light = prefs::load_prefs().light_theme;
        let en = d.english();
        theme::apply_css(
            &self.css_provider,
            light,
            d.surface_style(),
            d.ui_scale(),
            m.mist_rgb,
            m.color_hex,
            &d.lightbar_hex(),
        );
        self.hero_code_lbl.set_text(&format!("{} ▾", m.code));
        for (k, dot) in &self.proto_dots {
            if *k == mode_key {
                dot.add_css_class("df-pdot-on");
            } else {
                dot.remove_css_class("df-pdot-on");
            }
        }
        for (k, btn) in &self.mode_pop_btns {
            if *k == mode_key {
                btn.add_css_class("df-pop-active");
            } else {
                btn.remove_css_class("df-pop-active");
            }
        }
        let specs = keycaps_for_mode(mode_key);
        for (w, sp) in self.keycaps.iter().zip(specs) {
            *w.spec.borrow_mut() = sp;
            {
                let mut ist = w.icon_state.borrow_mut();
                ist.action = sp.action;
                ist.nav_only = sp.nav_only;
            }
            w.icon_area.queue_draw();
            w.title_lbl
                .set_text(if en { sp.label_en } else { sp.label_zh });
        }
    }

    pub fn update(&self, data: &AppData, socket: &Path, on_refresh: &Rc<dyn Fn()>) {
        *self.last_data.borrow_mut() = data.clone();
        self.toggle_mem.borrow_mut().record(data);
        let online = data.online();
        let light = prefs::load_prefs().light_theme;
        let en = data.english();

        let daemon_mode = data.effective_mode();
        let effective_mode = match self.opt_mode.borrow().as_deref() {
            Some(opt) if opt == daemon_mode => {
                drop(self.opt_mode.borrow());
                *self.opt_mode.borrow_mut() = None;
                self.opt_mode_armed.set(false);
                daemon_mode.to_string()
            }
            Some(opt) if !self.opt_mode_armed.get() => opt.to_string(),
            Some(opt) => opt.to_string(),
            None => daemon_mode.to_string(),
        };
        let m = mode_info(&effective_mode);

        // Theme & Emblem state sync
        theme::apply_css(
            &self.css_provider,
            light,
            data.surface_style(),
            data.ui_scale(),
            m.mist_rgb,
            m.color_hex,
            &data.lightbar_hex(),
        );
        self.led_txt_lbl.set_text(if en { "LED" } else { "灯条" });
        self.hero_eyebrow_lbl.set_text(if en {
            "MODE · WHEEL/CLICK"
        } else {
            "MODE · 滚轮/点击"
        });
        self.tile_bot_lbl
            .set_text(if en { "Polling" } else { "高频轮询" });
        {
            let mut es = self.emblem_state.borrow_mut();
            let was_online = self.prev_online.get();
            es.online = online;
            es.edge = data.is_edge();
            es.paused = data.paused();
            es.light_theme = light;
            es.battery = data.battery();
            if online && !was_online {
                es.trigger_connect();
            }
            if es.mode != effective_mode {
                es.trigger_mode_switch(&effective_mode);
            }
            self.prev_online.set(online);
        }
        self.emblem_area.queue_draw();
        self.mode_led_area.queue_draw();

        // Header Profile + Battery
        let pname = data.profile_name();
        let display_prof = if pname.eq_ignore_ascii_case("global") {
            if en { "Global" } else { "全局默认" }
        } else {
            &pname
        };
        self.profile_lbl.set_text(display_prof);

        let conn_str = match data.transport() {
            "usb" => "USB",
            "bluetooth" => "BT",
            _ => "OFF",
        };
        if online {
            let batt_txt = data
                .battery()
                .map(|(p, c)| format!("{p}%{}", if c { "⚡" } else { "" }))
                .unwrap_or_else(|| "--".into());
            self.batt_lbl
                .set_text(&format!("🔋 {batt_txt} · {conn_str}"));
        } else {
            self.batt_lbl.set_text("🔋 -- · OFF");
        }

        // Rebuild profile popover list
        while let Some(child) = self.profile_list_box.first_child() {
            self.profile_list_box.remove(&child);
        }
        let cur_pid = data.profile_id();
        for (pid, name, is_global) in &data.profiles {
            let lbl = if *is_global && name.eq_ignore_ascii_case("global") {
                "全局默认".to_string()
            } else {
                name.clone()
            };
            let b = Button::with_label(&lbl);
            if *pid == cur_pid {
                b.add_css_class("df-pop-active");
            }
            let pid_c = pid.clone();
            let sock = socket.to_path_buf();
            let r = on_refresh.clone();
            let pop = self.profile_popover.clone();
            b.connect_clicked(move |_| {
                pop.popdown();
                let r2 = r.clone();
                call_rpc_async(
                    sock.clone(),
                    "profile_select",
                    vec![json!(pid_c)],
                    move |_| r2(),
                );
            });
            self.profile_list_box.append(&b);
        }

        // Hero meta & dots
        self.hero_dev_lbl.set_text(if !online {
            "SCANNING"
        } else if data.is_edge() {
            "DS EDGE"
        } else {
            "DUALSENSE"
        });
        self.hero_code_lbl
            .set_text(&format!("{} ▾", if online { m.code } else { "OFF" }));
        for (k, dot) in &self.proto_dots {
            if *k == effective_mode {
                dot.add_css_class("df-pdot-on");
            } else {
                dot.remove_css_class("df-pdot-on");
            }
        }
        for (k, btn) in &self.mode_pop_btns {
            if *k == effective_mode {
                btn.add_css_class("df-pop-active");
            } else {
                btn.remove_css_class("df-pop-active");
            }
        }

        // Top-Right Universal Tile (Hide Physical vs Mic Mute in Direct)
        let is_direct = effective_mode == "direct";
        if is_direct {
            let muted = data.muted();
            self.tile_top_head.set_text("🎙 MIC");
            self.tile_top_lbl
                .set_text(if en { "Mic Mute" } else { "手柄静麦" });
            self.tile_top_dot
                .set_opacity(if muted { 1.0 } else { 0.25 });
            if muted {
                self.tile_top.add_css_class("df-btile-on");
            } else {
                self.tile_top.remove_css_class("df-btile-on");
            }
            {
                let mut ls = self.tile_top_led_st.borrow_mut();
                ls.text = if muted { "MUT".into() } else { "LIVE".into() };
                ls.tinted = muted;
                ls.rgb = m.rgb;
                ls.light_theme = light;
            }
        } else {
            let hide = self
                .opt_hide
                .borrow()
                .unwrap_or_else(|| data.hide_physical());
            self.tile_top_head.set_text("🛡 HIDE");
            self.tile_top_lbl
                .set_text(if en { "Hide Pad" } else { "隐藏实体" });
            self.tile_top_dot.set_opacity(if hide { 1.0 } else { 0.25 });
            if hide {
                self.tile_top.add_css_class("df-btile-on");
            } else {
                self.tile_top.remove_css_class("df-btile-on");
            }
            {
                let mut ls = self.tile_top_led_st.borrow_mut();
                ls.text = if hide { "ON".into() } else { "OFF".into() };
                ls.tinted = hide;
                ls.rgb = m.rgb;
                ls.light_theme = light;
            }
        }
        self.tile_top_led.queue_draw();

        // Bottom-Right Universal Tile (1000Hz Polling)
        let oc_on = data.oc_enabled() || data.hz() >= 800;
        self.tile_bot_head
            .set_text(if oc_on { "⚡ OC ON" } else { "⚡ POLL" });
        if oc_on {
            self.tile_bot.add_css_class("df-btile-on");
        } else {
            self.tile_bot.remove_css_class("df-btile-on");
        }
        {
            let mut ls = self.tile_bot_led_st.borrow_mut();
            ls.text = if !online {
                "----".into()
            } else if oc_on {
                "1KHZ".into()
            } else if data.hz() > 0 {
                format!("{}H", data.hz().min(999))
            } else {
                "250H".into()
            };
            ls.tinted = oc_on && online;
            ls.rgb = m.rgb;
            ls.light_theme = light;
        }
        self.tile_bot_led.queue_draw();

        // Sliders
        self.syncing_widgets.set(true);
        let r = data.rumble_percent();
        self.rumble_scale.set_value(r as f64);
        self.rumble_val.set_text(&format!("{r}%"));
        let sv = data.speaker_volume();
        if sv < 0 {
            self.speaker_scale.set_value(50.0);
            self.speaker_val.set_label(if en { "Auto" } else { "自动" });
            self.speaker_val.add_css_class("df-auto-on");
        } else {
            self.speaker_scale.set_value(sv as f64);
            self.speaker_val.set_label(&format!("{sv}%"));
            self.speaker_val.remove_css_class("df-auto-on");
        }
        self.syncing_widgets.set(false);

        // Option F 2×2 Architectural Micro-Tiles + Cairo Vector Badges
        let specs = keycaps_for_mode(&effective_mode);
        for (w, sp) in self.keycaps.iter().zip(specs) {
            *w.spec.borrow_mut() = sp;
            w.title_lbl
                .set_text(if en { sp.label_en } else { sp.label_zh });
            let (is_on, sub) = match sp.action {
                "trig" => (data.trigger_enabled(), data.trigger_badge()),
                "a2h" => (
                    data.a2h_enabled(),
                    if data.a2h_enabled() {
                        "4CH".into()
                    } else {
                        "OFF".into()
                    },
                ),
                "touch" => (
                    data.touchpad_enabled(),
                    if data.touchpad_enabled() {
                        format!("{}%", data.touchpad_sens())
                    } else {
                        "OFF".into()
                    },
                ),
                "gyro" => (
                    data.gyro_enabled(),
                    if data.gyro_enabled() {
                        format!("{}%", data.gyro_sens())
                    } else {
                        "OFF".into()
                    },
                ),
                "led" => (
                    data.lightbar_enabled(),
                    if data.lightbar_enabled() {
                        "ON".into()
                    } else {
                        "OFF".into()
                    },
                ),
                "paused" => (
                    data.paused(),
                    if data.paused() {
                        "HOLD".into()
                    } else {
                        "RUN".into()
                    },
                ),
                _ => (false, "MAP".into()),
            };
            w.sub_lbl.set_text(&sub);
            w.frame.remove_css_class("df-ftile-on");
            w.frame.remove_css_class("df-ftile-nav");
            if sp.nav_only {
                w.frame.add_css_class("df-ftile-nav");
            } else if is_on {
                w.frame.add_css_class("df-ftile-on");
            }
            {
                let mut ist = w.icon_state.borrow_mut();
                ist.action = sp.action;
                ist.active = is_on && !sp.nav_only;
                ist.nav_only = sp.nav_only;
                ist.light_theme = light;
            }
            w.icon_area.queue_draw();
        }
    }
}

fn keycap_toggle_rpcs(
    action: &str,
    data: &AppData,
    mem: &ToggleMemory,
) -> Vec<(&'static str, Vec<Value>)> {
    let pid = data.profile_id();
    match action {
        "trig" => {
            if data.trigger_enabled() {
                let mut calls = Vec::new();
                if data.has_global_triggers() {
                    calls.push(("clear_global_triggers", vec![]));
                }
                calls.push((
                    "profile_patch",
                    vec![
                        json!({
                            "adaptive_triggers": { "sync": true, "left": "Off", "right": "Off" },
                            "override_native_triggers": false
                        }),
                        json!(pid),
                    ],
                ));
                calls
            } else {
                vec![(
                    "profile_patch",
                    vec![
                        json!({
                            "adaptive_triggers": mem.triggers,
                            "override_native_triggers": true
                        }),
                        json!(pid),
                    ],
                )]
            }
        }
        "a2h" => {
            let next = !data.a2h_enabled();
            vec![(
                "profile_patch",
                vec![json!({"audio_to_haptics": {"enabled": next}}), json!(pid)],
            )]
        }
        "touch" => {
            let next = if data.touchpad_enabled() {
                "Native"
            } else if mem.touchpad != "Native" && !mem.touchpad.is_empty() {
                mem.touchpad.as_str()
            } else {
                "Mouse"
            };
            vec![(
                "profile_patch",
                vec![json!({"touchpad": {"mode": next}}), json!(pid)],
            )]
        }
        "gyro" => {
            let fallback = if data.effective_mode() == "keyboard" {
                "Mouse"
            } else {
                "RightStick"
            };
            let next = if data.gyro_enabled() {
                "Off"
            } else {
                mem.gyro
                    .as_deref()
                    .filter(|m| *m != "Off")
                    .unwrap_or(fallback)
            };
            vec![(
                "profile_patch",
                vec![json!({"gyro": {"mode": next}}), json!(pid)],
            )]
        }
        "led" => {
            let next = if data.lightbar_enabled() {
                json!("Off")
            } else if mem.lightbar.as_str() != Some("Off") {
                mem.lightbar.clone()
            } else {
                json!("Blue")
            };
            vec![(
                "profile_patch",
                vec![json!({"lightbar_mode": next}), json!(pid)],
            )]
        }
        "paused" => {
            let next = !data.paused();
            vec![("set_paused", vec![json!(next)])]
        }
        _ => vec![],
    }
}

fn dispatch_keycap_toggle(
    action: &str,
    data: &AppData,
    mem: &ToggleMemory,
    socket: &Path,
    on_refresh: &Rc<dyn Fn()>,
) {
    let calls = keycap_toggle_rpcs(action, data, mem);
    let total = calls.len();
    for (i, (method, args)) in calls.into_iter().enumerate() {
        let r = on_refresh.clone();
        let is_last = i + 1 == total;
        call_rpc_async(socket.to_path_buf(), method, args, move |_| {
            if is_last {
                r();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dualflux_core::Profile;

    fn apply_profile_patch(profile: &mut Profile, patch: &Value) {
        let mut cur = serde_json::to_value(&*profile).unwrap();
        fn merge(target: &mut Value, patch: &Value, parent: &str) {
            for (k, v) in patch.as_object().unwrap() {
                assert!(target.get(k).is_some(), "unknown profile field: {k}");
                let tagged = matches!(k.as_str(), "curve" | "lightbar_mode")
                    || (parent == "adaptive_triggers" && matches!(k.as_str(), "left" | "right"));
                let slot = &mut target[k];
                if !tagged && slot.is_object() && v.is_object() {
                    merge(slot, v, k);
                } else {
                    *slot = v.clone();
                }
            }
        }
        merge(&mut cur, patch, "");
        *profile = serde_json::from_value(cur).expect("patch must deserialize into Profile");
    }

    #[test]
    fn keycap_toggles_roundtrip_all_actions_against_profile_schema() {
        let mut profile = Profile::default();
        let mut mem = ToggleMemory::default();
        let make_data = |p: &Profile, mode: &str| AppData {
            state: Some(json!({
                "model": "dualsense",
                "effective_mode": mode,
                "active_profile_id": p.id,
                "paused": false,
                "audio_to_haptics": p.audio_to_haptics,
                "global_triggers": null,
            })),
            profile: Some(serde_json::to_value(p).unwrap()),
            ..Default::default()
        };

        // Lightbar: CustomRgb -> Off -> CustomRgb
        profile.lightbar_mode = dualflux_core::profiles::LightbarMode::CustomRgb(12, 34, 56);
        let d = make_data(&profile, "direct");
        mem.record(&d);
        assert!(d.lightbar_enabled());
        for (method, args) in keycap_toggle_rpcs("led", &d, &mem) {
            assert_eq!(method, "profile_patch");
            apply_profile_patch(&mut profile, &args[0]);
        }
        assert_eq!(
            profile.lightbar_mode,
            dualflux_core::profiles::LightbarMode::Off
        );
        let d_off = make_data(&profile, "direct");
        mem.record(&d_off);
        assert!(!d_off.lightbar_enabled());
        for (method, args) in keycap_toggle_rpcs("led", &d_off, &mem) {
            assert_eq!(method, "profile_patch");
            apply_profile_patch(&mut profile, &args[0]);
        }
        assert_eq!(
            profile.lightbar_mode,
            dualflux_core::profiles::LightbarMode::CustomRgb(12, 34, 56)
        );

        // Triggers: Off -> On -> Off
        let d = make_data(&profile, "direct");
        assert!(!d.trigger_enabled());
        for (method, args) in keycap_toggle_rpcs("trig", &d, &mem) {
            assert_eq!(method, "profile_patch");
            apply_profile_patch(&mut profile, &args[0]);
        }
        assert!(profile.override_native_triggers);
        let d_on = make_data(&profile, "direct");
        mem.record(&d_on);
        assert!(d_on.trigger_enabled());
        for (method, args) in keycap_toggle_rpcs("trig", &d_on, &mem) {
            assert_eq!(method, "profile_patch");
            apply_profile_patch(&mut profile, &args[0]);
        }
        assert!(!profile.override_native_triggers);
        assert!(!make_data(&profile, "direct").trigger_enabled());

        // Touchpad: DialScroll -> Native -> DialScroll
        profile.touchpad.mode = dualflux_core::touchpad::TouchpadMode::DialScroll;
        let d = make_data(&profile, "keyboard");
        mem.record(&d);
        assert!(d.touchpad_enabled());
        for (_, args) in keycap_toggle_rpcs("touch", &d, &mem) {
            apply_profile_patch(&mut profile, &args[0]);
        }
        assert_eq!(
            profile.touchpad.mode,
            dualflux_core::touchpad::TouchpadMode::Native
        );
        let d_off = make_data(&profile, "keyboard");
        mem.record(&d_off);
        assert!(!d_off.touchpad_enabled());
        for (_, args) in keycap_toggle_rpcs("touch", &d_off, &mem) {
            apply_profile_patch(&mut profile, &args[0]);
        }
        assert_eq!(
            profile.touchpad.mode,
            dualflux_core::touchpad::TouchpadMode::DialScroll
        );

        // Gyro: Off -> Mouse (in keyboard mode) -> Off
        let d = make_data(&profile, "keyboard");
        assert!(!d.gyro_enabled());
        for (_, args) in keycap_toggle_rpcs("gyro", &d, &mem) {
            apply_profile_patch(&mut profile, &args[0]);
        }
        assert_eq!(profile.gyro.mode, dualflux_core::gyro::GyroMode::Mouse);
        let d_on = make_data(&profile, "keyboard");
        mem.record(&d_on);
        assert!(d_on.gyro_enabled());
        for (_, args) in keycap_toggle_rpcs("gyro", &d_on, &mem) {
            apply_profile_patch(&mut profile, &args[0]);
        }
        assert_eq!(profile.gyro.mode, dualflux_core::gyro::GyroMode::Off);

        // Audio-to-haptics: Off -> On -> Off
        let d = make_data(&profile, "direct");
        assert!(!d.a2h_enabled());
        for (_, args) in keycap_toggle_rpcs("a2h", &d, &mem) {
            apply_profile_patch(&mut profile, &args[0]);
        }
        assert!(profile.audio_to_haptics.enabled);
        let d_on = make_data(&profile, "direct");
        for (_, args) in keycap_toggle_rpcs("a2h", &d_on, &mem) {
            apply_profile_patch(&mut profile, &args[0]);
        }
        assert!(!profile.audio_to_haptics.enabled);
    }
}
