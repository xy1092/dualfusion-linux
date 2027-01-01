use std::cell::{Cell, RefCell};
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
    DrawingArea, EventControllerKey, EventControllerMotion, Fixed, GestureClick, Label,
    Orientation, Scale,
};
use serde_json::{Value, json};

use crate::draw::{RadialState, build_radial_canvas, mineral_hex_and_rgb};
use crate::layer;
use crate::model::{ARC_MODES, call_rpc_async, fetch_all_async};
use crate::theme;

const RADIAL_W: i32 = 760;
const RADIAL_H: i32 = 456;

fn build_wave_icon() -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width(22);
    area.set_content_height(22);
    area.set_draw_func(|_, cr, w, h| {
        let sc = w.min(h) as f64 / 24.0;
        cr.save().ok();
        cr.scale(sc, sc);
        cr.set_source_rgba(0.92, 0.93, 0.96, 0.85);
        cr.set_line_width(2.0);
        cr.set_line_cap(gtk4::cairo::LineCap::Round);
        cr.set_line_join(gtk4::cairo::LineJoin::Round);
        cr.move_to(2.0, 12.0);
        cr.line_to(5.0, 12.0);
        cr.line_to(7.5, 6.5);
        cr.line_to(11.0, 17.5);
        cr.line_to(14.5, 8.5);
        cr.line_to(17.0, 13.5);
        cr.line_to(19.0, 12.0);
        cr.line_to(22.0, 12.0);
        let _ = cr.stroke();
        cr.restore().ok();
    });
    area
}

fn build_battery_bar(pct: Rc<Cell<u64>>) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width(28);
    area.set_content_height(14);
    area.set_draw_func(move |_, cr, _w, _h| {
        let p = pct.get().min(100) as f64 / 100.0;
        cr.set_source_rgba(0.345, 0.725, 0.545, 0.82);
        cr.set_line_width(1.4);
        // Body rounded rect (x=1, y=2, w=22, h=10)
        cr.rectangle(1.5, 2.0, 21.0, 10.0);
        let _ = cr.stroke();
        // Positive cap
        cr.rectangle(23.5, 4.5, 2.5, 5.0);
        let _ = cr.fill();
        // Fill bar
        let fw = (17.0 * p).max(0.0);
        if fw > 0.5 {
            cr.set_source_rgb(0.345, 0.725, 0.545);
            cr.rectangle(3.5, 4.0, fw, 6.0);
            let _ = cr.fill();
        }
    });
    area
}

/// Builds and runs the Generic Linux GTK 4 Transparent Restrained Mineral Glass Radial HUD (`760 × 456`).
pub fn build_radial_window(
    app: &Application,
    socket: PathBuf,
    preview_mode: bool,
    css_provider: CssProvider,
) {
    let light = prefs::load_prefs().light_theme;
    let (init_hex, init_rgb) = mineral_hex_and_rgb(2);
    theme::apply_css(
        &css_provider,
        light,
        "solid",
        "standard",
        init_rgb,
        init_hex,
        init_hex,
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

    // 100% transparent root container — ZERO rectangular backdrop card!
    let root = GtkBox::new(Orientation::Horizontal, 30);
    root.add_css_class("df-rad-root");
    root.set_size_request(RADIAL_W, RADIAL_H);
    root.set_valign(Align::Center);
    root.set_halign(Align::Center);

    // ============================================================
    // Left Column: Floating Smoked-Glass Vertical Slider Pill
    // ============================================================
    let left_col = GtkBox::new(Orientation::Vertical, 11);
    left_col.add_css_class("df-rad-slider-pill");
    left_col.set_size_request(52, 310);
    left_col.set_halign(Align::Center);
    left_col.set_valign(Align::Center);

    let sl_icon = build_wave_icon();
    sl_icon.set_halign(Align::Center);

    let adj = Adjustment::new(82.0, 0.0, 100.0, 5.0, 5.0, 0.0);
    let vscale = Scale::new(Orientation::Vertical, Some(&adj));
    vscale.set_inverted(true);
    vscale.set_draw_value(false);
    vscale.set_vexpand(true);
    vscale.add_css_class("df-vscale");

    let sl_val_lbl = Label::new(Some("82%"));
    sl_val_lbl.add_css_class("df-rad-sl-val");
    sl_val_lbl.set_halign(Align::Center);

    left_col.append(&sl_icon);
    left_col.append(&vscale);
    left_col.append(&sl_val_lbl);

    // ============================================================
    // Center: 436×436 Transparent Restrained Mineral Glass Wheel
    // ============================================================
    let rad_state = Rc::new(RefCell::new(RadialState::default()));
    let last_css_idx = Rc::new(Cell::new(2usize));
    let rad_canvas = build_radial_canvas(rad_state.clone());
    rad_canvas.set_halign(Align::Center);
    rad_canvas.set_valign(Align::Center);

    let sync_accent_for_idx = {
        let css = css_provider.clone();
        let last_idx = last_css_idx.clone();
        Rc::new(move |idx: usize| {
            if last_idx.get() != idx {
                last_idx.set(idx);
                let (hex, rgb) = mineral_hex_and_rgb(idx);
                theme::apply_css(&css, light, "solid", "standard", rgb, hex, hex);
            }
        })
    };

    // Live mouse hover simulates 360° analog Right Stick deflection in preview mode
    {
        let rs = rad_state.clone();
        let sync_accent = sync_accent_for_idx.clone();
        let motion = EventControllerMotion::new();
        motion.connect_motion(move |_, x, y| {
            let dx = x - 218.0;
            let dy = y - 218.0;
            let dist = dx.hypot(dy);
            if dist > 28.0 {
                let mag = (dist / 184.0).clamp(0.0, 1.0);
                let ang_deg = dy.atan2(dx).to_degrees();
                let idx = {
                    let mut r = rs.borrow_mut();
                    r.set_analog_stick(ang_deg, mag);
                    r.focused_idx
                };
                sync_accent(idx);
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
    // Right Column: Floating [R1 改键模式] + Muted Mineral △□○✕ Diamond + Battery Pill
    // ============================================================
    let right_col = GtkBox::new(Orientation::Vertical, 18);
    right_col.set_size_request(188, 310);
    right_col.set_halign(Align::Center);
    right_col.set_valign(Align::Center);

    let r1_btn = Button::new();
    r1_btn.add_css_class("df-rad-r1");
    r1_btn.set_halign(Align::Center);
    let r1_row = GtkBox::new(Orientation::Horizontal, 8);
    r1_row.set_valign(Align::Center);
    let r1_cap = Label::new(Some("R1"));
    r1_cap.add_css_class("df-rad-r1-cap");
    let r1_txt = Label::new(Some("改键模式"));
    r1_row.append(&r1_cap);
    r1_row.append(&r1_txt);
    r1_btn.set_child(Some(&r1_row));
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
    diamond.set_size_request(184, 184);
    diamond.set_halign(Align::Center);

    let make_ps = |glyph: &str, lbl: &str, sym_cls: &str, btn_cls: &str| -> (Button, Label) {
        let b = Button::new();
        b.add_css_class("df-ps-btn");
        b.add_css_class(btn_cls);
        let c = GtkBox::new(Orientation::Vertical, 2);
        c.set_valign(Align::Center);
        c.set_halign(Align::Center);
        let g = Label::new(Some(glyph));
        g.add_css_class(sym_cls);
        let t = Label::new(Some(lbl));
        t.add_css_class("df-ps-lbl");
        c.append(&g);
        c.append(&t);
        b.set_child(Some(&c));
        (b, t)
    };

    let (btn_tri, lbl_tri) = make_ps("△", "暂停", "df-ps-sym-tri", "df-ps-tri");
    let (btn_sq, lbl_sq) = make_ps("□", "隐藏", "df-ps-sym-sq", "df-ps-sq");
    let (btn_cir, lbl_cir) = make_ps("○", "退出", "df-ps-sym-cir", "df-ps-cir");
    let (btn_x, lbl_x) = make_ps("✕", "方案", "df-ps-sym-x", "df-ps-x");

    diamond.put(&btn_tri, 61.0, 0.0);
    diamond.put(&btn_sq, 0.0, 61.0);
    diamond.put(&btn_cir, 122.0, 61.0);
    diamond.put(&btn_x, 61.0, 122.0);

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

    let batt_pill = GtkBox::new(Orientation::Horizontal, 8);
    batt_pill.add_css_class("df-rad-batt-pill");
    batt_pill.set_halign(Align::Center);
    let batt_pct_cell = Rc::new(Cell::new(95u64));
    let batt_bar = build_battery_bar(batt_pct_cell.clone());
    batt_bar.set_valign(Align::Center);
    let batt_txt = Label::new(Some("95%"));
    batt_txt.add_css_class("df-rad-batt-txt");
    batt_pill.append(&batt_bar);
    batt_pill.append(&batt_txt);

    right_col.append(&r1_btn);
    right_col.append(&diamond);
    right_col.append(&batt_pill);

    root.append(&left_col);
    root.append(&rad_canvas);
    root.append(&right_col);
    window.set_child(Some(&root));

    // Slider manual adjustment in preview mode
    {
        let sock = socket.clone();
        let lbl = sl_val_lbl.clone();
        vscale.connect_value_changed(move |sc| {
            let v = sc.value().round() as u64;
            lbl.set_text(&format!("{v}%"));
            if preview_mode {
                call_rpc_async(sock.clone(), "set_rumble", vec![json!(v)], |_| {});
            }
        });
    }

    // Initial state hydration
    {
        let rs = rad_state.clone();
        let bp = batt_pct_cell.clone();
        let bbar = batt_bar.clone();
        let btxt = batt_txt.clone();
        let vs = vscale.clone();
        let sl_lbl = sl_val_lbl.clone();
        let bsq = btn_sq.clone();
        let btri = btn_tri.clone();
        let r1l = r1_txt.clone();
        let ltri = lbl_tri.clone();
        let lsq = lbl_sq.clone();
        let lcir = lbl_cir.clone();
        let lx = lbl_x.clone();
        let sync_accent = sync_accent_for_idx.clone();
        fetch_all_async(socket.clone(), true, move |data| {
            let en = data.english();
            if en {
                r1l.set_text("Remap");
                ltri.set_text("Hold");
                lsq.set_text("Hide");
                lcir.set_text("Exit");
                lx.set_text("Prof");
            }
            let mode = data.effective_mode();
            let idx = RadialState::sector_index_for_mode(mode);
            sync_accent(idx);
            {
                let mut r = rs.borrow_mut();
                r.active_idx = idx;
                r.set_stick_from_sector(idx);
                r.online = data.online();
                r.english = en;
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
                bp.set(pct);
                btxt.set_text(&format!("{pct}%"));
                bbar.queue_draw();
            }
            let rmb = data.rumble_percent();
            vs.set_value(rmb as f64);
            sl_lbl.set_text(&format!("{rmb}%"));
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
        let sl_lbl = sl_val_lbl.clone();
        let bsq = btn_sq.clone();
        let btri = btn_tri.clone();
        let sync_accent = sync_accent_for_idx.clone();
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
                            let idx = {
                                let mut r = rs.borrow_mut();
                                if let (Some(ang), Some(mag)) = (
                                    d.get("right_stick_angle_deg").and_then(Value::as_f64),
                                    d.get("right_stick_magnitude").and_then(Value::as_f64),
                                ) {
                                    r.set_analog_stick(ang, mag);
                                }
                                if let Some(sec) =
                                    d.get("highlighted_sector").and_then(Value::as_str)
                                    && sec != "none"
                                {
                                    r.focused_idx = RadialState::sector_index_for_mode(sec);
                                }
                                r.focused_idx
                            };
                            sync_accent(idx);
                            if let Some(sv) = d.get("slider_value").and_then(Value::as_f64) {
                                let clamped = sv.clamp(0.0, 100.0);
                                vs.set_value(clamped);
                                sl_lbl.set_text(&format!("{}%", clamped.round() as u64));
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
