use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

use gtk4::DrawingArea;
use gtk4::prelude::*;

use crate::model::mode_info;

#[derive(Clone, Debug)]
pub struct OrbState {
    pub online: bool,
    pub edge: bool,
    pub paused: bool,
    pub mode: String,
    pub battery: Option<(u64, bool)>,
}

impl Default for OrbState {
    fn default() -> Self {
        Self {
            online: false,
            edge: false,
            paused: false,
            mode: "direct".into(),
            battery: None,
        }
    }
}

/// Builds the Cairo-drawn Living Dual-Orb matching AkiR1n/DualFusion Win11 aesthetic.
pub fn build_dual_orb(state: Rc<RefCell<OrbState>>) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width(166);
    area.set_content_height(144);
    area.set_draw_func(move |_area, cr, _w, _h| {
        let s = state.borrow();
        let m = mode_info(&s.mode);
        let is_direct = s.mode == "direct";
        let (in_r, in_g, in_b) = if !s.online {
            (0.212, 0.220, 0.243)
        } else if s.edge {
            (0.576, 0.200, 0.918)
        } else {
            (0.294, 0.545, 0.961)
        };
        let (out_r, out_g, out_b) = if s.online && !s.paused {
            m.rgb
        } else {
            (0.420, 0.447, 0.502)
        };

        let cx1 = 66.0;
        let cy1 = 62.0;
        let r_ring = 46.0;

        // Battery ring background track (280 deg sweep starting at 130 deg)
        let start_rad = 130.0_f64.to_radians();
        let full_sweep = 280.0_f64.to_radians();
        cr.set_line_width(4.2);
        cr.set_line_cap(gtk4::cairo::LineCap::Round);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.11);
        cr.arc(cx1, cy1, r_ring, start_rad, start_rad + full_sweep);
        let _ = cr.stroke();

        if let Some((pct, _chg)) = s.battery {
            let frac = (pct.clamp(4, 100) as f64) / 100.0;
            if pct <= 20 {
                cr.set_source_rgb(0.961, 0.620, 0.043);
            } else {
                cr.set_source_rgb(in_r, in_g, in_b);
            }
            cr.arc(cx1, cy1, r_ring, start_rad, start_rad + full_sweep * frac);
            let _ = cr.stroke();
        }

        // Back-left matte DualSense orb
        cr.set_source_rgb(in_r, in_g, in_b);
        cr.arc(cx1, cy1, 37.0, 0.0, 2.0 * PI);
        let _ = cr.fill();

        // Battery percentage label in the bottom opening
        if let Some((pct, chg)) = s.battery {
            let txt = if chg {
                format!("{pct}%⚡")
            } else {
                format!("{pct}%")
            };
            if pct <= 20 {
                cr.set_source_rgb(0.984, 0.749, 0.141);
            } else {
                cr.set_source_rgb(0.435, 0.659, 1.0);
            }
            cr.select_font_face(
                "sans-serif",
                gtk4::cairo::FontSlant::Normal,
                gtk4::cairo::FontWeight::Bold,
            );
            cr.set_font_size(12.0);
            if let Ok(ext) = cr.text_extents(&txt) {
                cr.move_to(54.0 - ext.width() / 2.0, 121.0);
                let _ = cr.show_text(&txt);
            }
        }

        // Cutout halo behind front-right orb
        let cx2 = 106.0;
        let cy2 = 89.0;
        cr.set_source_rgb(0.125, 0.125, 0.133);
        cr.arc(cx2, cy2, 41.0, 0.0, 2.0 * PI);
        let _ = cr.fill();

        // Front-right protocol output orb
        if is_direct {
            cr.set_source_rgb(0.145, 0.173, 0.180);
            cr.arc(cx2, cy2, 34.0, 0.0, 2.0 * PI);
            let _ = cr.fill();
            cr.set_source_rgb(out_r, out_g, out_b);
            cr.set_line_width(6.0);
            cr.arc(cx2, cy2, 34.0, 0.0, 2.0 * PI);
            let _ = cr.stroke();
            cr.arc(cx2, cy2, 5.5, 0.0, 2.0 * PI);
            let _ = cr.fill();
        } else {
            cr.set_source_rgb(out_r, out_g, out_b);
            cr.arc(cx2, cy2, 36.5, 0.0, 2.0 * PI);
            let _ = cr.fill();

            let glyph = if s.paused { "Ⅱ" } else { m.glyph };
            cr.set_source_rgb(1.0, 1.0, 1.0);
            cr.select_font_face(
                "sans-serif",
                gtk4::cairo::FontSlant::Normal,
                gtk4::cairo::FontWeight::Bold,
            );
            cr.set_font_size(29.0);
            if let Ok(ext) = cr.text_extents(glyph) {
                cr.move_to(
                    cx2 - ext.width() / 2.0 - ext.x_bearing(),
                    cy2 - ext.height() / 2.0 - ext.y_bearing(),
                );
                let _ = cr.show_text(glyph);
            }
        }
    });
    area
}

#[derive(Clone, Debug)]
pub struct StickCurveState {
    pub deadzone: f64,
    pub anti_deadzone: f64,
    pub outer_deadzone: f64,
    pub exponent: f64,
    pub accent: (f64, f64, f64),
}

impl Default for StickCurveState {
    fn default() -> Self {
        Self {
            deadzone: 0.08,
            anti_deadzone: 0.0,
            outer_deadzone: 0.0,
            exponent: 1.0,
            accent: (0.867, 0.722, 0.596),
        }
    }
}

pub fn build_curve_graph(state: Rc<RefCell<StickCurveState>>) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_height(112);
    area.set_hexpand(true);
    area.set_draw_func(move |_area, cr, w, h| {
        let s = state.borrow();
        let wf = w as f64;
        let hf = h as f64;
        let pad = 10.0;
        let gw = (wf - pad * 2.0).max(10.0);
        let gh = (hf - pad * 2.0).max(10.0);

        // Dark rounded background
        cr.set_source_rgb(0.11, 0.11, 0.125);
        cr.rectangle(0.0, 0.0, wf, hf);
        let _ = cr.fill();

        // Grid lines
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.06);
        cr.set_line_width(1.0);
        for i in 1..4 {
            let x = pad + gw * (i as f64 / 4.0);
            let y = pad + gh * (i as f64 / 4.0);
            cr.move_to(x, pad);
            cr.line_to(x, pad + gh);
            cr.move_to(pad, y);
            cr.line_to(pad + gw, y);
        }
        let _ = cr.stroke();

        // Deadzone band
        let dz = s.deadzone.clamp(0.0, 0.45);
        let odz = s.outer_deadzone.clamp(0.0, 0.45);
        cr.set_source_rgba(0.839, 0.271, 0.420, 0.22);
        cr.rectangle(pad, pad, gw * dz, gh);
        let _ = cr.fill();
        if odz > 0.0 {
            cr.set_source_rgba(0.95, 0.65, 0.2, 0.18);
            cr.rectangle(pad + gw * (1.0 - odz), pad, gw * odz, gh);
            let _ = cr.fill();
        }

        // Response curve
        let (ar, ag, ab) = s.accent;
        cr.set_source_rgb(ar, ag, ab);
        cr.set_line_width(2.2);
        let steps = 48;
        for i in 0..=steps {
            let x_in = i as f64 / steps as f64;
            let span = (1.0 - dz - odz).max(0.05);
            let y_out = if x_in <= dz {
                0.0
            } else {
                let norm = ((x_in - dz) / span).clamp(0.0, 1.0);
                let shaped = norm.powf(s.exponent.max(0.2));
                (s.anti_deadzone + shaped * (1.0 - s.anti_deadzone)).clamp(0.0, 1.0)
            };
            let px = pad + x_in * gw;
            let py = pad + (1.0 - y_out) * gh;
            if i == 0 {
                cr.move_to(px, py);
            } else {
                cr.line_to(px, py);
            }
        }
        cr.stroke().ok();
    });
    area
}

#[derive(Clone, Debug)]
pub struct TriggerCurveState {
    pub mode: String,
    pub start: f64,     // 0..=9 (zone index)
    pub end: f64,       // 1..=9 (zone index)
    pub force: f64,     // 1..=8
    pub end_force: f64, // 1..=8 (SlopeFeedback)
    pub snap: f64,      // 1..=8 (Bow rebound)
    pub freq_hz: f64,   // 5..=60 (Vibration)
    pub side_label: String,
    pub accent: (f64, f64, f64),
}

impl Default for TriggerCurveState {
    fn default() -> Self {
        Self {
            mode: "Off".into(),
            start: 2.0,
            end: 6.0,
            force: 5.0,
            end_force: 7.0,
            snap: 5.0,
            freq_hz: 24.0,
            side_label: "L2 + R2".into(),
            accent: (0.867, 0.722, 0.596),
        }
    }
}

/// Live Cairo Adaptive Trigger resistance curve graph (Travel 0..9 vs Force 0..8).
pub fn build_trigger_graph(state: Rc<RefCell<TriggerCurveState>>) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_height(112);
    area.set_hexpand(true);
    area.set_draw_func(move |_area, cr, w, h| {
        let s = state.borrow();
        let wf = w as f64;
        let hf = h as f64;
        let pad_l = 12.0;
        let pad_r = 12.0;
        let pad_t = 18.0;
        let pad_b = 18.0;
        let gw = (wf - pad_l - pad_r).max(10.0);
        let gh = (hf - pad_t - pad_b).max(10.0);
        let (ar, ag, ab) = s.accent;

        // Dark background
        cr.set_source_rgb(0.11, 0.11, 0.125);
        cr.rectangle(0.0, 0.0, wf, hf);
        let _ = cr.fill();

        // 10-zone vertical grid (0..=9) + horizontal force lines
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.055);
        cr.set_line_width(1.0);
        for z in 1..9 {
            let x = pad_l + gw * (z as f64 / 9.0);
            cr.move_to(x, pad_t);
            cr.line_to(x, pad_t + gh);
        }
        for i in 0..=2 {
            let y = pad_t + gh * (i as f64 / 2.0);
            cr.move_to(pad_l, y);
            cr.line_to(pad_l + gw, y);
        }
        let _ = cr.stroke();

        // Tiny axis labels & active side badge
        cr.select_font_face(
            "Sans",
            gtk4::cairo::FontSlant::Normal,
            gtk4::cairo::FontWeight::Normal,
        );
        cr.set_font_size(9.0);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.42);
        cr.move_to(pad_l, 12.0);
        let _ = cr.show_text(&format!("{} · 阻力曲线", s.side_label));
        cr.move_to(pad_l, hf - 5.0);
        let _ = cr.show_text("行程 0");
        cr.move_to(pad_l + gw - 34.0, hf - 5.0);
        let _ = cr.show_text("满程 9");

        let x_of = |zone: f64| pad_l + (zone.clamp(0.0, 9.0) / 9.0) * gw;
        let y_of = |force: f64| pad_t + (1.0 - (force.clamp(0.0, 8.0) / 8.0)) * gh;
        let base_y = pad_t + gh;

        match s.mode.as_str() {
            "Off" => {
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.22);
                cr.set_dash(&[4.0, 4.0], 0.0);
                cr.set_line_width(1.6);
                cr.move_to(pad_l, base_y - 1.0);
                cr.line_to(pad_l + gw, base_y - 1.0);
                let _ = cr.stroke();
                cr.set_dash(&[], 0.0);

                cr.set_font_size(10.5);
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.42);
                let msg = "无硬件阻力 · 交由游戏原生控制";
                if let Ok(ext) = cr.text_extents(msg) {
                    cr.move_to(
                        pad_l + (gw - ext.width()) / 2.0,
                        pad_t + gh / 2.0 + ext.height() / 2.0,
                    );
                    let _ = cr.show_text(msg);
                }
            }
            "Feedback" => {
                let x0 = x_of(s.start);
                let y1 = y_of(s.force);
                cr.set_source_rgba(ar, ag, ab, 0.18);
                cr.move_to(x0, base_y);
                cr.line_to(x0, y1);
                cr.line_to(pad_l + gw, y1);
                cr.line_to(pad_l + gw, base_y);
                cr.close_path();
                let _ = cr.fill();

                cr.set_source_rgb(ar, ag, ab);
                cr.set_line_width(2.2);
                cr.move_to(pad_l, base_y);
                cr.line_to(x0, base_y);
                cr.line_to(x0, y1);
                cr.line_to(pad_l + gw, y1);
                let _ = cr.stroke();
            }
            "Weapon" => {
                let x0 = x_of(s.start);
                let x1 = x_of(s.end.max(s.start + 1.0));
                let y1 = y_of(s.force);
                cr.set_source_rgba(ar, ag, ab, 0.22);
                cr.rectangle(x0, y1, (x1 - x0).max(2.0), base_y - y1);
                let _ = cr.fill();

                // Crisp break-point highlight line
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.45);
                cr.set_dash(&[3.0, 3.0], 0.0);
                cr.set_line_width(1.1);
                cr.move_to(x1, pad_t);
                cr.line_to(x1, base_y);
                let _ = cr.stroke();
                cr.set_dash(&[], 0.0);

                cr.set_source_rgb(ar, ag, ab);
                cr.set_line_width(2.3);
                cr.move_to(pad_l, base_y);
                cr.line_to(x0, base_y);
                cr.line_to(x0, y1);
                cr.line_to(x1, y1);
                cr.line_to(x1, base_y);
                cr.line_to(pad_l + gw, base_y);
                let _ = cr.stroke();
            }
            "Bow" => {
                let x0 = x_of(s.start);
                let x1 = x_of(s.end.max(s.start + 1.0));
                let y_f = y_of(s.force);
                let y_snap = y_of(s.snap);

                // Draw tension area
                cr.set_source_rgba(ar, ag, ab, 0.20);
                cr.move_to(x0, base_y);
                cr.line_to(x0, y_f);
                cr.line_to(x1, y_f);
                cr.line_to(x1, base_y);
                cr.close_path();
                let _ = cr.fill();

                // Snap-back rebound indicator (dashed secondary curve)
                cr.set_source_rgba(0.38, 0.78, 0.98, 0.85);
                cr.set_dash(&[4.0, 3.0], 0.0);
                cr.set_line_width(1.7);
                cr.move_to(x0, y_snap);
                cr.line_to(x1, y_snap);
                let _ = cr.stroke();
                cr.set_dash(&[], 0.0);

                // Main draw curve
                cr.set_source_rgb(ar, ag, ab);
                cr.set_line_width(2.2);
                cr.move_to(pad_l, base_y);
                cr.line_to(x0, base_y);
                cr.line_to(x0, y_f);
                cr.line_to(x1, y_f);
                cr.line_to(x1, base_y);
                cr.line_to(pad_l + gw, base_y);
                let _ = cr.stroke();
            }
            "SlopeFeedback" => {
                let x0 = x_of(s.start);
                let x1 = x_of(s.end.max(s.start + 1.0));
                let y0 = y_of(s.force);
                let y1 = y_of(s.end_force);

                cr.set_source_rgba(ar, ag, ab, 0.20);
                cr.move_to(x0, base_y);
                cr.line_to(x0, y0);
                cr.line_to(x1, y1);
                cr.line_to(x1, base_y);
                cr.close_path();
                let _ = cr.fill();

                cr.set_source_rgb(ar, ag, ab);
                cr.set_line_width(2.2);
                cr.move_to(pad_l, base_y);
                cr.line_to(x0, base_y);
                cr.line_to(x0, y0);
                cr.line_to(x1, y1);
                cr.line_to(x1, base_y);
                cr.line_to(pad_l + gw, base_y);
                let _ = cr.stroke();
            }
            "Vibration" => {
                let x0 = x_of(s.start);
                let amp_h = ((s.force / 8.0) * gh * 0.42).max(3.0);
                let mid_y = base_y - amp_h - 3.0;
                let span = (pad_l + gw - x0).max(4.0);
                let cycles = (s.freq_hz / 6.0).clamp(2.0, 14.0);

                // Soft envelope fill
                cr.set_source_rgba(ar, ag, ab, 0.14);
                cr.rectangle(x0, mid_y - amp_h, span, amp_h * 2.0);
                let _ = cr.fill();

                cr.set_source_rgb(ar, ag, ab);
                cr.set_line_width(2.0);
                cr.move_to(pad_l, base_y);
                cr.line_to(x0, base_y);
                let samples = 72;
                for i in 0..=samples {
                    let t = i as f64 / samples as f64;
                    let px = x0 + t * span;
                    let py = (mid_y - (t * cycles * std::f64::consts::TAU).sin() * amp_h)
                        .clamp(pad_t, base_y);
                    cr.line_to(px, py);
                }
                let _ = cr.stroke();
            }
            _ => {}
        }
    });
    area
}

#[derive(Clone, Debug)]
pub struct PadTelemetry {
    pub lx: f64,
    pub ly: f64,
    pub rx: f64,
    pub ry: f64,
    pub l2: f64,
    pub r2: f64,
    pub buttons: u32,
    pub accent: (f64, f64, f64),
}

impl Default for PadTelemetry {
    fn default() -> Self {
        Self {
            lx: 128.0,
            ly: 128.0,
            rx: 128.0,
            ry: 128.0,
            l2: 0.0,
            r2: 0.0,
            buttons: 0,
            accent: (0.867, 0.722, 0.596),
        }
    }
}

/// Interactive Cairo DualSense controller silhouette for real-time Hardware Testing.
pub fn build_controller_map(tel: Rc<RefCell<PadTelemetry>>) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_height(150);
    area.set_hexpand(true);
    area.set_draw_func(move |_area, cr, w, h| {
        let t = tel.borrow();
        let (ar, ag, ab) = t.accent;
        let scale = ((w as f64) / 320.0).min((h as f64) / 150.0);
        let ox = ((w as f64) - 320.0 * scale) / 2.0;
        let oy = ((h as f64) - 150.0 * scale) / 2.0;
        cr.translate(ox, oy);
        cr.scale(scale, scale);

        let pressed = |bit: u32| (t.buttons & (1u32 << bit)) != 0;

        // L2 / R2 analog fill bars
        let l2_frac = (t.l2 / 255.0).clamp(0.0, 1.0);
        let r2_frac = (t.r2 / 255.0).clamp(0.0, 1.0);
        for (bx, frac) in [(48.0, l2_frac), (218.0, r2_frac)] {
            cr.set_source_rgb(0.15, 0.16, 0.19);
            cr.rectangle(bx, 8.0, 54.0, 9.0);
            let _ = cr.fill();
            cr.set_source_rgb(ar, ag, ab);
            cr.rectangle(bx, 8.0, 54.0 * frac, 9.0);
            let _ = cr.fill();
        }

        // L1 / R1 bumpers
        for (bx, bit) in [(48.0, 8u32), (218.0, 9u32)] {
            if pressed(bit) {
                cr.set_source_rgb(ar, ag, ab);
            } else {
                cr.set_source_rgb(0.20, 0.21, 0.24);
            }
            cr.rectangle(bx, 22.0, 54.0, 8.0);
            let _ = cr.fill();
        }

        // Body silhouette
        cr.set_source_rgb(0.145, 0.150, 0.175);
        cr.move_to(54.0, 34.0);
        cr.line_to(266.0, 34.0);
        cr.curve_to(292.0, 38.0, 304.0, 86.0, 294.0, 130.0);
        cr.curve_to(286.0, 146.0, 260.0, 144.0, 244.0, 114.0);
        cr.line_to(220.0, 102.0);
        cr.line_to(100.0, 102.0);
        cr.line_to(76.0, 114.0);
        cr.curve_to(60.0, 144.0, 34.0, 146.0, 26.0, 130.0);
        cr.curve_to(16.0, 86.0, 28.0, 38.0, 54.0, 34.0);
        cr.close_path();
        let _ = cr.fill_preserve();
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.12);
        cr.set_line_width(1.5);
        let _ = cr.stroke();

        // Touchpad + lightbar strips
        if pressed(17) {
            cr.set_source_rgba(ar, ag, ab, 0.35);
        } else {
            cr.set_source_rgb(0.11, 0.115, 0.135);
        }
        cr.rectangle(116.0, 38.0, 88.0, 34.0);
        let _ = cr.fill();
        cr.set_source_rgb(0.294, 0.545, 0.961);
        cr.set_line_width(2.2);
        cr.move_to(114.0, 39.0);
        cr.line_to(117.0, 71.0);
        cr.move_to(206.0, 39.0);
        cr.line_to(203.0, 71.0);
        let _ = cr.stroke();

        // D-Pad (bits 0=Up, 1=Right, 2=Down, 3=Left)
        for (dx, dy, bit) in [
            (72.0, 50.0, 0u32),
            (85.0, 62.0, 1u32),
            (72.0, 74.0, 2u32),
            (59.0, 62.0, 3u32),
        ] {
            if pressed(bit) {
                cr.set_source_rgb(ar, ag, ab);
            } else {
                cr.set_source_rgb(0.22, 0.23, 0.27);
            }
            cr.rectangle(dx - 5.5, dy - 5.5, 11.0, 11.0);
            let _ = cr.fill();
        }

        // Face buttons (4=Square, 5=Cross, 6=Circle, 7=Triangle)
        for (fx, fy, bit, col) in [
            (234.0, 62.0, 4u32, (0.76, 0.51, 0.95)),
            (248.0, 75.0, 5u32, (0.37, 0.65, 0.98)),
            (262.0, 62.0, 6u32, (0.94, 0.39, 0.45)),
            (248.0, 49.0, 7u32, (0.29, 0.85, 0.60)),
        ] {
            if pressed(bit) {
                cr.set_source_rgb(col.0, col.1, col.2);
                cr.arc(fx, fy, 6.5, 0.0, 2.0 * PI);
                let _ = cr.fill();
            } else {
                cr.set_source_rgb(0.18, 0.19, 0.22);
                cr.arc(fx, fy, 6.5, 0.0, 2.0 * PI);
                let _ = cr.fill_preserve();
                cr.set_source_rgb(col.0, col.1, col.2);
                cr.set_line_width(1.4);
                let _ = cr.stroke();
            }
        }

        // Left & Right sticks with live displacement
        for (sx, sy, ax, ay, bit) in [
            (116.0, 92.0, t.lx, t.ly, 14u32),
            (204.0, 92.0, t.rx, t.ry, 15u32),
        ] {
            cr.set_source_rgb(0.11, 0.115, 0.13);
            cr.arc(sx, sy, 16.0, 0.0, 2.0 * PI);
            let _ = cr.fill_preserve();
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.16);
            cr.set_line_width(1.2);
            let _ = cr.stroke();

            let nx = ((ax - 128.0) / 128.0).clamp(-1.0, 1.0);
            let ny = ((ay - 128.0) / 128.0).clamp(-1.0, 1.0);
            if pressed(bit) {
                cr.set_source_rgb(ar, ag, ab);
            } else {
                cr.set_source_rgb(0.28, 0.30, 0.36);
            }
            cr.arc(sx + nx * 8.0, sy + ny * 8.0, 9.0, 0.0, 2.0 * PI);
            let _ = cr.fill();
        }

        // PS button
        if pressed(16) {
            cr.set_source_rgb(ar, ag, ab);
        } else {
            cr.set_source_rgb(0.24, 0.25, 0.29);
        }
        cr.arc(160.0, 88.0, 6.5, 0.0, 2.0 * PI);
        let _ = cr.fill();
    });
    area
}
