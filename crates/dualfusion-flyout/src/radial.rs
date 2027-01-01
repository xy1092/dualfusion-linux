use std::cell::RefCell;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use dualfusion_desktop::prefs;
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Adjustment, Align, Application, ApplicationWindow, Box as GtkBox, Button, CssProvider,
    EventControllerKey, EventControllerMotion, Fixed, GestureClick, Label, Orientation, Scale,
};
use serde_json::{Value, json};

use crate::draw::{Led5State, RadialState, build_led_5x7, build_radial_canvas};
use crate::layer;
use crate::model::{ARC_MODES, call_rpc_async, fetch_all_async, mode_info};
use crate::theme;

const RADIAL_W: i32 = 464;
const RADIAL_H: i32 = 288;

/// Builds and runs the Generic Linux GTK 4 Nothing OS 3.0 Stick-Focused Radial HUD (`464 × 288`).
pub fn build_radial_window(
    app: &Application,
    socket: PathBuf,
    preview_mode: bool,
    css_provider: CssProvider,
) {
    let light = prefs::load_prefs().light_theme;
    theme::apply_css(
        &css_provider,
        light,
        "solid",
        "standard",
        "142, 169, 240",
        "#8EA9F0",
        "#8EA9F0",
    );

    let window = ApplicationWindow::builder()
        .application(app)
        .title("DualFusion Radial")
        .decorated(false)
        .resizable(false)
        .default_width(RADIAL_W)
        .default_height(RADIAL_H)
        .build();
    window.add_css_class("df-window");
    layer::init_radial_layer_shell(&window, "center", preview_mode);

    let root = GtkBox::new(Orientation::Horizontal, 10);
    root.add_css_class("df-rad-card");
    root.set_size_request(RADIAL_W, RADIAL_H);
    root.set_valign(Align::Center);
    root.set_halign(Align::Center);

    // ============================================================
    // Left Column: Vertical Nothing Dotted Slider + 5×7 LED Readout
    // ============================================================
    let left_col = GtkBox::new(Orientation::Vertical, 8);
    left_col.set_size_request(44, 240);
    left_col.set_halign(Align::Center);
    left_col.set_valign(Align::Center);

    let sl_icon = Label::new(Some("∿"));
    sl_icon.add_css_class("df-muted");

    let adj = Adjustment::new(82.0, 0.0, 100.0, 5.0, 5.0, 0.0);
    let vscale = Scale::new(Orientation::Vertical, Some(&adj));
    vscale.set_inverted(true);
    vscale.set_draw_value(false);
    vscale.set_vexpand(true);
    vscale.add_css_class("df-vscale");

    let sl_led_st = Rc::new(RefCell::new(Led5State {
        text: "82%".into(),
        tinted: false,
        rgb: (0.557, 0.663, 0.941),
        light_theme: light,
    }));
    let sl_led = build_led_5x7(sl_led_st.clone(), 1.5, 4);
    sl_led.set_halign(Align::Center);

    left_col.append(&sl_icon);
    left_col.append(&vscale);
    left_col.append(&sl_led);

    // ============================================================
    // Center: 248×248 Nothing OS 3.0 Stick-Focused 5-Wedge Ring
    // ============================================================
    let rad_state = Rc::new(RefCell::new(RadialState {
        light_theme: light,
        ..Default::default()
    }));
    let rad_canvas = build_radial_canvas(rad_state.clone());
    rad_canvas.set_halign(Align::Center);
    rad_canvas.set_valign(Align::Center);

    // Live mouse hover simulates 360° analog Right Stick deflection in preview mode!
    {
        let rs = rad_state.clone();
        let motion = EventControllerMotion::new();
        motion.connect_motion(move |_, x, y| {
            let dx = x - 124.0;
            let dy = y - 124.0;
            let dist = dx.hypot(dy);
            if dist > 18.0 {
                let mag = (dist / 108.0).clamp(0.0, 1.0);
                let ang_deg = dy.atan2(dx).to_degrees();
                rs.borrow_mut().set_analog_stick(ang_deg, mag);
            }
        });
        rad_canvas.add_controller(motion);
    }
    {
        let rs = rad_state.clone();
        let sock = socket.clone();
        let win = window.clone();
        let click = GestureClick::new();
        click.connect_released(move |_, _, _, _| {
            let idx = rs.borrow().focused_idx;
            let mode_key = ARC_MODES[idx].key;
            rs.borrow_mut().active_idx = idx;
            call_rpc_async(
                sock.clone(),
                "set_mode",
                vec![json!(mode_key), json!("auto")],
                |_| {},
            );
            if !preview_mode {
                win.close();
            }
        });
        rad_canvas.add_controller(click);
    }

    // ============================================================
    // Right Column: [R1 改键] + Spatial △□○✕ Diamond + LED Battery
    // ============================================================
    let right_col = GtkBox::new(Orientation::Vertical, 10);
    right_col.set_size_request(126, 240);
    right_col.set_halign(Align::Center);
    right_col.set_valign(Align::Center);

    let r1_btn = Button::with_label("R1  改键");
    r1_btn.add_css_class("df-rad-r1");
    r1_btn.set_halign(Align::Center);
    {
        let sock = socket.clone();
        let win = window.clone();
        r1_btn.connect_clicked(move |_| {
            call_rpc_async(
                sock.clone(),
                "radial_action",
                vec![json!("quick_remap")],
                |_| {},
            );
            win.close();
        });
    }

    let diamond = Fixed::new();
    diamond.set_size_request(124, 124);
    diamond.set_halign(Align::Center);

    let make_ps = |glyph: &str, lbl: &str| -> Button {
        let b = Button::new();
        b.add_css_class("df-ps-btn");
        let c = GtkBox::new(Orientation::Vertical, 1);
        c.set_valign(Align::Center);
        c.set_halign(Align::Center);
        let g = Label::new(Some(glyph));
        let t = Label::new(Some(lbl));
        c.append(&g);
        c.append(&t);
        b.set_child(Some(&c));
        b
    };

    let btn_tri = make_ps("△", "暂停");
    let btn_sq = make_ps("□", "隐藏");
    let btn_cir = make_ps("○", "退出");
    let btn_x = make_ps("✕", "方案");

    diamond.put(&btn_tri, 41.0, 2.0);
    diamond.put(&btn_sq, 2.0, 41.0);
    diamond.put(&btn_cir, 80.0, 41.0);
    diamond.put(&btn_x, 41.0, 80.0);

    {
        let sock = socket.clone();
        btn_tri.connect_clicked(move |_| {
            call_rpc_async(
                sock.clone(),
                "radial_action",
                vec![json!("toggle_pause")],
                |_| {},
            );
        });
    }
    {
        let sock = socket.clone();
        btn_sq.connect_clicked(move |_| {
            call_rpc_async(
                sock.clone(),
                "radial_action",
                vec![json!("toggle_hide_physical")],
                |_| {},
            );
        });
    }
    {
        let sock = socket.clone();
        let win = window.clone();
        btn_cir.connect_clicked(move |_| {
            call_rpc_async(sock.clone(), "radial_action", vec![json!("close")], |_| {});
            win.close();
        });
    }
    {
        let sock = socket.clone();
        btn_x.connect_clicked(move |_| {
            call_rpc_async(
                sock.clone(),
                "radial_action",
                vec![json!("save_for_foreground")],
                |_| {},
            );
        });
    }

    let batt_row = GtkBox::new(Orientation::Horizontal, 6);
    batt_row.set_halign(Align::Center);
    let batt_ic = Label::new(Some("🔋"));
    batt_ic.add_css_class("df-muted");
    let batt_led_st = Rc::new(RefCell::new(Led5State {
        text: "94%".into(),
        tinted: false,
        rgb: (0.475, 0.788, 0.608),
        light_theme: light,
    }));
    let batt_led = build_led_5x7(batt_led_st.clone(), 1.5, 4);
    batt_row.append(&batt_ic);
    batt_row.append(&batt_led);

    right_col.append(&r1_btn);
    right_col.append(&diamond);
    right_col.append(&batt_row);

    root.append(&left_col);
    root.append(&rad_canvas);
    root.append(&right_col);
    window.set_child(Some(&root));

    // Slider manual adjustment in preview mode
    {
        let sock = socket.clone();
        let st = sl_led_st.clone();
        let sl_draw = sl_led.clone();
        vscale.connect_value_changed(move |sc| {
            let v = sc.value().round() as u64;
            st.borrow_mut().text = format!("{v}%");
            sl_draw.queue_draw();
            if preview_mode {
                call_rpc_async(sock.clone(), "set_rumble", vec![json!(v)], |_| {});
            }
        });
    }

    // Initial state hydration
    {
        let rs = rad_state.clone();
        let bs = batt_led_st.clone();
        let bl = batt_led.clone();
        let ss = sl_led_st.clone();
        let sl = sl_led.clone();
        let vs = vscale.clone();
        let bsq = btn_sq.clone();
        let btri = btn_tri.clone();
        let r1b = r1_btn.clone();
        let css = css_provider.clone();
        fetch_all_async(socket.clone(), true, move |data| {
            let en = data.english();
            if en {
                r1b.set_label("R1  Remap");
            }
            let mode = data.effective_mode();
            let idx = RadialState::sector_index_for_mode(mode);
            let m = mode_info(mode);
            theme::apply_css(
                &css,
                light,
                data.surface_style(),
                data.ui_scale(),
                m.mist_rgb,
                m.color_hex,
                &data.lightbar_hex(),
            );
            {
                let mut r = rs.borrow_mut();
                r.active_idx = idx;
                r.set_stick_from_sector(idx);
                r.online = data.online();
                let pn = data.profile_name();
                r.profile_name = if pn.eq_ignore_ascii_case("global") {
                    if en {
                        "Global".into()
                    } else {
                        "全局默认".into()
                    }
                } else {
                    pn
                };
            }
            if let Some((pct, _)) = data.battery() {
                bs.borrow_mut().text = format!("{pct}%");
                bl.queue_draw();
            }
            let rmb = data.rumble_percent();
            vs.set_value(rmb as f64);
            ss.borrow_mut().text = format!("{rmb}%");
            sl.queue_draw();
            if data.hide_physical() {
                bsq.add_css_class("df-ps-on");
            }
            if data.paused() {
                btri.add_css_class("df-ps-on");
            }
        });
    }

    // Live Topic::Radial background subscription for real controller stick deflection!
    {
        let (tx, rx) = mpsc::channel::<Value>();
        let sock_bg = socket.clone();
        thread::spawn(move || {
            let Ok(mut stream) = UnixStream::connect(&sock_bg) else {
                return;
            };
            let sub = json!({
                "id": 1,
                "version": "v1",
                "op": "subscribe",
                "topics": ["radial", "state"],
                "telemetry_hz": 60
            });
            let Ok(mut req) = serde_json::to_vec(&sub) else {
                return;
            };
            req.push(b'\n');
            if stream
                .write_all(&req)
                .and_then(|()| stream.flush())
                .is_err()
            {
                return;
            }
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if let Ok(v) = serde_json::from_str::<Value>(&line)
                            && tx.send(v).is_err()
                        {
                            break;
                        }
                    }
                }
            }
        });

        let rs = rad_state.clone();
        let win = window.clone();
        let vs = vscale.clone();
        let ss = sl_led_st.clone();
        let sl = sl_led.clone();
        let bsq = btn_sq.clone();
        let btri = btn_tri.clone();
        glib::timeout_add_local(Duration::from_millis(16), move || {
            while let Ok(v) = rx.try_recv() {
                match v.get("topic").and_then(Value::as_str) {
                    Some("radial") => {
                        if let Some(d) = v.get("data") {
                            if !preview_mode
                                && d.get("open").and_then(Value::as_bool) == Some(false)
                            {
                                win.close();
                                return glib::ControlFlow::Break;
                            }
                            let mut r = rs.borrow_mut();
                            if let (Some(ang), Some(mag)) = (
                                d.get("right_stick_angle_deg").and_then(Value::as_f64),
                                d.get("right_stick_magnitude").and_then(Value::as_f64),
                            ) {
                                r.set_analog_stick(ang, mag);
                            }
                            if let Some(sec) = d.get("highlighted_sector").and_then(Value::as_str)
                                && sec != "none"
                            {
                                r.focused_idx = RadialState::sector_index_for_mode(sec);
                            }
                            if let Some(sv) = d.get("slider_value").and_then(Value::as_f64) {
                                let clamped = sv.clamp(0.0, 100.0);
                                vs.set_value(clamped);
                                ss.borrow_mut().text = format!("{}%", clamped.round() as u64);
                                sl.queue_draw();
                            }
                        }
                    }
                    Some("state") => {
                        if let Some(d) = v.get("data") {
                            if d.get("hide_physical").and_then(Value::as_bool) == Some(true) {
                                bsq.add_css_class("df-ps-on");
                            } else {
                                bsq.remove_css_class("df-ps-on");
                            }
                            if d.get("paused").and_then(Value::as_bool) == Some(true) {
                                btri.add_css_class("df-ps-on");
                            } else {
                                btri.remove_css_class("df-ps-on");
                            }
                        }
                    }
                    _ => {}
                }
            }
            glib::ControlFlow::Continue
        });
    }

    // Esc closes radial preview
    {
        let keys = EventControllerKey::new();
        let win = window.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                win.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        window.add_controller(keys);
    }

    window.present();
}
