use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;
use std::time::Instant;

use gtk4::DrawingArea;
use gtk4::glib;
use gtk4::prelude::*;

use crate::model::{ARC_MODES, mode_info};

#[derive(Clone, Debug)]
pub struct EmblemState {
    pub online: bool,
    pub edge: bool,
    pub paused: bool,
    pub light_theme: bool,
    pub mode: String,
    pub battery: Option<(u64, bool)>,
    pub conn_level: f64,
    pub conn_vel: f64,
    pub spin_deg: f64,
    pub detent_deg: f64,
    pub detent_target: f64,
    pub switch_t: f64,
    pub ripple_t: f64,
    pub prev_rgb: (f64, f64, f64),
    pub last_tick: Instant,
}

impl Default for EmblemState {
    fn default() -> Self {
        Self {
            online: false,
            edge: false,
            paused: false,
            light_theme: false,
            mode: "direct".into(),
            battery: None,
            conn_level: 0.0,
            conn_vel: 0.0,
            spin_deg: 0.0,
            detent_deg: 0.0,
            detent_target: 0.0,
            switch_t: 1.0,
            ripple_t: 1.0,
            prev_rgb: (0.451, 0.776, 0.800),
            last_tick: Instant::now(),
        }
    }
}

impl EmblemState {
    pub fn trigger_mode_switch(&mut self, next_mode: &str) {
        self.prev_rgb = mode_info(&self.mode).rgb;
        self.mode = next_mode.to_string();
        self.switch_t = 0.0;
        self.detent_target += 180.0;
    }

    pub fn trigger_connect(&mut self) {
        self.ripple_t = 0.0;
    }

    pub fn step(&mut self, now: Instant) -> bool {
        let dt = now
            .duration_since(self.last_tick)
            .as_secs_f64()
            .clamp(0.001, 0.05);
        self.last_tick = now;

        let target = if self.online { 1.0 } else { 0.0 };
        let stiffness = if self.online { 190.0 } else { 95.0 };
        let damping = 16.5;
        let force = (target - self.conn_level) * stiffness;
        self.conn_vel = (self.conn_vel + force * dt) * (1.0 - damping * dt).max(0.0);
        self.conn_level = (self.conn_level + self.conn_vel * dt).clamp(0.0, 1.12);

        if self.switch_t < 1.0 {
            self.switch_t = (self.switch_t + dt / 0.30).min(1.0);
        }
        if self.ripple_t < 1.0 {
            self.ripple_t = (self.ripple_t + dt / 0.52).min(1.0);
        }

        if !self.online {
            self.spin_deg = (self.spin_deg + dt * 48.0) % 360.0;
        } else {
            self.spin_deg += (0.0 - self.spin_deg) * (dt * 8.0).min(1.0);
        }
        self.detent_deg += (self.detent_target - self.detent_deg) * (dt * 11.5).min(1.0);

        !self.online
            || self.switch_t < 1.0
            || self.ripple_t < 1.0
            || (self.conn_level - target).abs() > 0.003
            || self.conn_vel.abs() > 0.005
            || (self.detent_target - self.detent_deg).abs() > 0.25
            || self.spin_deg.abs() > 0.25
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn lerp_rgb(a: (f64, f64, f64), b: (f64, f64, f64), t: f64) -> (f64, f64, f64) {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t))
}

/// Draw Machined 24-tick Emblem #5 onto any Cairo context centered at `(cx, cy)` with box `sz`.
#[allow(clippy::too_many_arguments)]
pub fn draw_emblem_24(
    cr: &gtk4::cairo::Context,
    cx: f64,
    cy: f64,
    sz: f64,
    online: bool,
    light: bool,
    tint: (f64, f64, f64),
    ang_deg: f64,
    ripple_t: f64,
) {
    cr.save().ok();
    cr.translate(cx, cy);

    // 24 perimeter dial ticks
    for i in 0..24 {
        let a = (i as f64 / 24.0) * 2.0 * PI;
        let major = i % 6 == 0;
        let r0 = sz * 0.425;
        let r1 = sz * if major { 0.485 } else { 0.460 };
        cr.move_to(a.cos() * r0, a.sin() * r0);
        cr.line_to(a.cos() * r1, a.sin() * r1);
        if light {
            cr.set_source_rgba(0.086, 0.094, 0.118, if major { 0.46 } else { 0.18 });
        } else {
            cr.set_source_rgba(0.925, 0.937, 0.961, if major { 0.46 } else { 0.16 });
        }
        cr.set_line_width(if major { 1.15 } else { 0.8 });
        let _ = cr.stroke();
    }

    if online && ripple_t < 1.0 {
        let rip = 1.0 - ripple_t;
        cr.arc(0.0, 0.0, sz * (0.24 + ripple_t * 0.24), 0.0, 2.0 * PI);
        cr.set_source_rgba(tint.0, tint.1, tint.2, rip * 0.45);
        cr.set_line_width(1.4);
        let _ = cr.stroke();
    }

    cr.rotate(ang_deg.to_radians());
    let r = sz * 0.31;
    cr.set_line_cap(gtk4::cairo::LineCap::Round);
    cr.set_line_width((sz * 0.092).max(1.7));

    // Upper silver/ink arc
    if online {
        if light {
            cr.set_source_rgb(0.102, 0.110, 0.133);
        } else {
            cr.set_source_rgb(0.925, 0.937, 0.961);
        }
    } else {
        cr.set_source_rgb(0.416, 0.439, 0.502);
    }
    cr.arc(0.0, 0.0, r, -PI * 0.86, -PI * 0.14);
    let _ = cr.stroke();

    // Lower protocol signal arc
    if online {
        cr.set_source_rgb(tint.0, tint.1, tint.2);
    } else {
        cr.set_source_rgb(0.298, 0.317, 0.369);
    }
    cr.arc(0.0, 0.0, r, PI * 0.14, PI * 0.86);
    let _ = cr.stroke();

    // Center core
    let core_r = (sz * 0.072).max(1.8);
    cr.arc(0.0, 0.0, core_r, 0.0, 2.0 * PI);
    if online {
        cr.set_source_rgb(tint.0, tint.1, tint.2);
        let _ = cr.fill();
    } else {
        cr.set_source_rgb(0.439, 0.463, 0.522);
        cr.set_line_width(1.3);
        let _ = cr.stroke();
    }
    cr.restore().ok();
}

/// Builds Machined 24-tick Emblem #5 widget with live 60fps spin & mode-switch detent motion.
pub fn build_magnetic_emblem(state: Rc<RefCell<EmblemState>>, sz: i32) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width(sz);
    area.set_content_height(sz);

    let st_draw = state.clone();
    area.set_draw_func(move |_area, cr, w, h| {
        let s = st_draw.borrow();
        let m = mode_info(&s.mode);
        let tint = if s.paused {
            (0.49, 0.54, 0.62)
        } else {
            lerp_rgb(s.prev_rgb, m.rgb, (s.switch_t * 1.4).min(1.0))
        };
        let ang = -35.0 + s.spin_deg + s.detent_deg;
        draw_emblem_24(
            cr,
            w as f64 / 2.0,
            h as f64 / 2.0,
            (w.min(h) as f64).max(20.0),
            s.online,
            s.light_theme,
            tint,
            ang,
            s.ripple_t,
        );
    });

    area.add_tick_callback(move |widget, _| {
        if state.borrow_mut().step(Instant::now()) {
            widget.queue_draw();
        }
        glib::ControlFlow::Continue
    });

    area
}

/* =========================================================
5×7 CIRCULAR LED DOT-MATRIX RENDERER (ON / OFF / 1KHZ / 94%)
========================================================= */

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        '6' => [
            0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000, 0b10000,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '%' => [
            0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011,
        ],
        _ => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
    }
}

pub fn draw_led_5x7(
    cr: &gtk4::cairo::Context,
    x0: f64,
    y0: f64,
    text: &str,
    px: f64,
    lit_rgb: (f64, f64, f64),
    light_theme: bool,
) {
    let mut cx_off = 0.0;
    for ch in text.chars() {
        let g = glyph_5x7(ch);
        for (r, row) in g.iter().enumerate() {
            for c in 0..5 {
                let on = ((row >> (4 - c)) & 1) != 0;
                let cx = x0 + (cx_off + c as f64) * px + px * 0.5;
                let cy = y0 + r as f64 * px + px * 0.5;
                if on {
                    cr.set_source_rgb(lit_rgb.0, lit_rgb.1, lit_rgb.2);
                    cr.arc(cx, cy, px * 0.42, 0.0, 2.0 * PI);
                } else {
                    if light_theme {
                        cr.set_source_rgba(0.65, 0.68, 0.74, 0.42);
                    } else {
                        cr.set_source_rgba(0.21, 0.23, 0.28, 0.55);
                    }
                    cr.arc(cx, cy, px * 0.23, 0.0, 2.0 * PI);
                }
                let _ = cr.fill();
            }
        }
        cx_off += 6.0;
    }
}

#[derive(Clone, Debug)]
pub struct Led5State {
    pub text: String,
    pub tinted: bool,
    pub rgb: (f64, f64, f64),
    pub light_theme: bool,
}

pub fn build_led_5x7(state: Rc<RefCell<Led5State>>, px: f64, max_chars: usize) -> DrawingArea {
    let area = DrawingArea::new();
    let w = ((max_chars * 6).saturating_sub(1) as f64 * px).ceil() as i32 + 2;
    let h = (7.0 * px).ceil() as i32 + 2;
    area.set_content_width(w);
    area.set_content_height(h);
    area.set_draw_func(move |_a, cr, aw, ah| {
        let s = state.borrow();
        let n = s.text.chars().count();
        let tw = if n == 0 { 0.0 } else { (n * 6 - 1) as f64 * px };
        let th = 7.0 * px;
        let x0 = (aw as f64 - tw).max(0.0);
        let y0 = ((ah as f64 - th) / 2.0).max(0.0);
        let lit = if s.tinted {
            s.rgb
        } else if s.light_theme {
            (0.102, 0.110, 0.133)
        } else {
            (0.925, 0.937, 0.961)
        };
        draw_led_5x7(cr, x0, y0, &s.text, px, lit, s.light_theme);
    });
    area
}

/* =========================================================
16PX UNIFONT CIRCULAR LED DOT-MATRIX (虚拟 DS5 / 原生直连 / XBOX 360)
========================================================= */

fn glyph_u16(ch: char) -> Option<(u8, [u16; 15])> {
    match ch {
        '虚' => Some((
            16,
            [
                0x01f8, 0x0100, 0x3ffc, 0x2104, 0x2160, 0x2f88, 0x2108, 0x20f8, 0x2240, 0x3248,
                0x2a48, 0x2a50, 0x4240, 0x5ffc, 0x8000,
            ],
        )),
        '拟' => Some((
            16,
            [
                0x1088, 0x1048, 0x1228, 0xfa28, 0x1208, 0x1208, 0x1a08, 0x3208, 0xd208, 0x1210,
                0x1298, 0x1324, 0x1224, 0x5042, 0x2082,
            ],
        )),
        '原' => Some((
            16,
            [
                0x3ffe, 0x2080, 0x2100, 0x27f0, 0x2410, 0x2410, 0x27f0, 0x2410, 0x2410, 0x27f0,
                0x2080, 0x2490, 0x4888, 0x5284, 0x8100,
            ],
        )),
        '生' => Some((
            16,
            [
                0x1100, 0x1100, 0x1100, 0x3ffc, 0x2100, 0x4100, 0x8100, 0x0100, 0x3ff8, 0x0100,
                0x0100, 0x0100, 0x0100, 0xfffe, 0x0000,
            ],
        )),
        '直' => Some((
            16,
            [
                0x0100, 0x7ffc, 0x0100, 0x1ff0, 0x1010, 0x1010, 0x1ff0, 0x1010, 0x1ff0, 0x1010,
                0x1ff0, 0x1010, 0x1010, 0xfffe, 0x0000,
            ],
        )),
        '连' => Some((
            16,
            [
                0x2040, 0x17fe, 0x1080, 0x00a0, 0x0120, 0xf3fc, 0x1020, 0x1020, 0x1020, 0x17fe,
                0x1020, 0x1020, 0x2820, 0x47fe, 0x0000,
            ],
        )),
        '键' => Some((
            16,
            [
                0x2010, 0x3b7c, 0x2114, 0x41fe, 0x7a14, 0xa27c, 0x2710, 0xf97c, 0x2510, 0x25fe,
                0x2210, 0x2a10, 0x3500, 0x28fe, 0x0000,
            ],
        )),
        '鼠' => Some((
            16,
            [
                0x38f8, 0x2008, 0x3ef8, 0x2008, 0x2008, 0x3ff8, 0x0000, 0x2948, 0x2528, 0x2108,
                0x2948, 0x252a, 0x210a, 0x2d66, 0x3182,
            ],
        )),
        '映' => Some((
            16,
            [
                0x0020, 0x7820, 0x49fc, 0x4924, 0x4924, 0x7924, 0x4924, 0x4924, 0x4bfe, 0x4820,
                0x7850, 0x4850, 0x0088, 0x0104, 0x0202,
            ],
        )),
        '射' => Some((
            16,
            [
                0x1008, 0x3e08, 0x2208, 0x3efe, 0x2208, 0x3e08, 0x2208, 0x2248, 0xfe28, 0x0628,
                0x0a08, 0x1208, 0x2208, 0x4a28, 0x0410,
            ],
        )),
        '寻' => Some((
            16,
            [
                0x3ff8, 0x0008, 0x0008, 0x1ff8, 0x0008, 0x0008, 0x3ff8, 0x0020, 0x0020, 0xfffe,
                0x0820, 0x0420, 0x0420, 0x00a0, 0x0040,
            ],
        )),
        '航' => Some((
            16,
            [
                0x2020, 0x7c00, 0x45fc, 0x6400, 0x5400, 0x54f0, 0xfc90, 0x4490, 0x6490, 0x5490,
                0x5492, 0x4492, 0x4512, 0x550e, 0x8a00,
            ],
        )),
        '中' => Some((
            16,
            [
                0x0100, 0x0100, 0x0100, 0x3ff8, 0x2108, 0x2108, 0x2108, 0x2108, 0x2108, 0x3ff8,
                0x2108, 0x0100, 0x0100, 0x0100, 0x0100,
            ],
        )),
        'D' => Some((
            8,
            [
                0x0000, 0x0000, 0x0000, 0x0078, 0x0044, 0x0042, 0x0042, 0x0042, 0x0042, 0x0042,
                0x0042, 0x0044, 0x0078, 0x0000, 0x0000,
            ],
        )),
        'S' => Some((
            8,
            [
                0x0000, 0x0000, 0x0000, 0x003c, 0x0042, 0x0042, 0x0040, 0x0030, 0x000c, 0x0002,
                0x0042, 0x0042, 0x003c, 0x0000, 0x0000,
            ],
        )),
        '5' => Some((
            8,
            [
                0x0000, 0x0000, 0x0000, 0x007e, 0x0040, 0x0040, 0x0040, 0x007c, 0x0002, 0x0002,
                0x0002, 0x0042, 0x003c, 0x0000, 0x0000,
            ],
        )),
        '4' => Some((
            8,
            [
                0x0000, 0x0000, 0x0000, 0x0004, 0x000c, 0x0014, 0x0024, 0x0044, 0x0044, 0x007e,
                0x0004, 0x0004, 0x0004, 0x0000, 0x0000,
            ],
        )),
        'X' => Some((
            8,
            [
                0x0000, 0x0000, 0x0000, 0x0042, 0x0042, 0x0024, 0x0024, 0x0018, 0x0018, 0x0024,
                0x0024, 0x0042, 0x0042, 0x0000, 0x0000,
            ],
        )),
        'B' => Some((
            8,
            [
                0x0000, 0x0000, 0x0000, 0x007c, 0x0042, 0x0042, 0x0042, 0x007c, 0x0042, 0x0042,
                0x0042, 0x0042, 0x007c, 0x0000, 0x0000,
            ],
        )),
        'O' => Some((
            8,
            [
                0x0000, 0x0000, 0x0000, 0x003c, 0x0042, 0x0042, 0x0042, 0x0042, 0x0042, 0x0042,
                0x0042, 0x0042, 0x003c, 0x0000, 0x0000,
            ],
        )),
        '3' => Some((
            8,
            [
                0x0000, 0x0000, 0x0000, 0x003c, 0x0042, 0x0042, 0x0002, 0x001c, 0x0002, 0x0002,
                0x0042, 0x0042, 0x003c, 0x0000, 0x0000,
            ],
        )),
        '6' => Some((
            8,
            [
                0x0000, 0x0000, 0x0000, 0x001c, 0x0020, 0x0040, 0x0040, 0x007c, 0x0042, 0x0042,
                0x0042, 0x0042, 0x003c, 0x0000, 0x0000,
            ],
        )),
        '0' => Some((
            8,
            [
                0x0000, 0x0000, 0x0000, 0x0018, 0x0024, 0x0042, 0x0046, 0x004a, 0x0052, 0x0062,
                0x0042, 0x0024, 0x0018, 0x0000, 0x0000,
            ],
        )),
        ' ' => Some((5, [0; 15])),
        _ => None,
    }
}

pub fn measure_u16(text: &str, px: f64) -> (f64, f64) {
    let chars: Vec<char> = text.chars().collect();
    let mut x = 0.0;
    for (i, &ch) in chars.iter().enumerate() {
        let w = glyph_u16(ch).map(|(w, _)| w as f64).unwrap_or(8.0);
        let next_w = chars
            .get(i + 1)
            .and_then(|&n| glyph_u16(n).map(|(nw, _)| nw))
            .unwrap_or(0);
        let gap = if ch == ' ' || chars.get(i + 1) == Some(&' ') {
            0.0
        } else if w >= 16.0 && next_w >= 16 {
            2.0
        } else {
            1.0
        };
        x += w + gap;
    }
    (x * px, 15.0 * px)
}

pub fn draw_led_16(
    cr: &gtk4::cairo::Context,
    x0: f64,
    y0: f64,
    text: &str,
    px: f64,
    lit_rgb: (f64, f64, f64),
) {
    let chars: Vec<char> = text.chars().collect();
    cr.set_source_rgb(lit_rgb.0, lit_rgb.1, lit_rgb.2);
    let mut x = 0.0;
    let r = px * 0.50;
    for (i, &ch) in chars.iter().enumerate() {
        let Some((w, rows)) = glyph_u16(ch) else {
            x += 8.0;
            continue;
        };
        for (rr, &bits) in rows.iter().enumerate() {
            for c in 0..(w as usize) {
                if ((bits >> (w as usize - 1 - c)) & 1) != 0 {
                    let cx = x0 + (x + c as f64) * px + px * 0.5;
                    let cy = y0 + rr as f64 * px + px * 0.5;
                    cr.arc(cx, cy, r, 0.0, 2.0 * PI);
                    let _ = cr.fill();
                }
            }
        }
        let next_w = chars
            .get(i + 1)
            .and_then(|&n| glyph_u16(n).map(|(nw, _)| nw))
            .unwrap_or(0);
        let gap = if ch == ' ' || chars.get(i + 1) == Some(&' ') {
            0.0
        } else if w >= 16 && next_w >= 16 {
            2.0
        } else {
            1.0
        };
        x += w as f64 + gap;
    }
}

/// Builds a crisp proportional 16px circular LED dot-matrix mode readout (zero background moiré).
pub fn build_led_mode_16(state: Rc<RefCell<EmblemState>>, px: f64) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width((74.0 * px).ceil() as i32);
    area.set_content_height((15.0 * px).ceil() as i32 + 2);
    area.set_draw_func(move |_a, cr, _w, h| {
        let s = state.borrow();
        let text = if s.online {
            mode_info(&s.mode).led_name
        } else {
            "寻航中"
        };
        let (_, th) = measure_u16(text, px);
        let lit = if s.light_theme {
            (0.102, 0.110, 0.133)
        } else {
            (0.925, 0.937, 0.961)
        };
        draw_led_16(cr, 0.0, ((h as f64 - th) / 2.0).max(0.0), text, px, lit);
    });
    area
}

/* =========================================================
CAIRO VECTOR FEATURE ICONS FOR OPTION F MICRO-TILE BADGES
========================================================= */

#[derive(Clone, Copy, Debug)]
pub struct FeatureIconState {
    pub action: &'static str,
    pub active: bool,
    pub nav_only: bool,
    pub light_theme: bool,
}

pub fn build_feature_icon(state: Rc<RefCell<FeatureIconState>>, size: i32) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width(size);
    area.set_content_height(size);
    area.set_draw_func(move |_a, cr, w, h| {
        let st = *state.borrow();
        let col = if st.active {
            if st.light_theme {
                (0.949, 0.953, 0.965)
            } else {
                (0.071, 0.078, 0.102)
            }
        } else if st.nav_only {
            if st.light_theme {
                (0.102, 0.110, 0.133)
            } else {
                (0.925, 0.937, 0.961)
            }
        } else if st.light_theme {
            (0.333, 0.349, 0.400)
        } else {
            (0.722, 0.741, 0.792)
        };

        let s = w.min(h) as f64;
        let sc = s / 16.0;
        cr.save().ok();
        cr.translate((w as f64 - s) * 0.5, (h as f64 - s) * 0.5);
        cr.scale(sc, sc);
        cr.set_source_rgb(col.0, col.1, col.2);
        cr.set_line_width(1.65);
        cr.set_line_cap(gtk4::cairo::LineCap::Round);
        cr.set_line_join(gtk4::cairo::LineJoin::Round);

        match st.action {
            "trig" => {
                // Adaptive Trigger lever contour
                cr.move_to(3.8, 3.2);
                cr.line_to(11.4, 3.2);
                cr.curve_to(12.2, 3.2, 12.6, 3.8, 12.4, 4.7);
                cr.line_to(11.3, 10.6);
                cr.curve_to(11.0, 12.2, 9.8, 13.0, 8.6, 13.0);
                cr.line_to(7.8, 13.0);
                cr.curve_to(8.5, 10.8, 8.8, 8.4, 8.2, 6.4);
                cr.line_to(3.8, 6.4);
                cr.close_path();
                let _ = cr.stroke();
            }
            "a2h" => {
                // Audio-to-Haptics waveform pulse
                cr.move_to(1.6, 8.0);
                cr.line_to(4.2, 8.0);
                cr.line_to(5.9, 3.4);
                cr.line_to(8.1, 12.6);
                cr.line_to(10.3, 5.2);
                cr.line_to(11.8, 8.0);
                cr.line_to(14.4, 8.0);
                let _ = cr.stroke();
            }
            "touch" => {
                // Touchpad / Mouse capsule + scroll notch
                let (x, y, rw, rh, r) = (4.2, 1.8, 7.6, 12.4, 3.8);
                cr.new_path();
                cr.arc(x + r, y + r, r, PI, 1.5 * PI);
                cr.arc(x + rw - r, y + r, r, 1.5 * PI, 2.0 * PI);
                cr.arc(x + rw - r, y + rh - r, r, 0.0, 0.5 * PI);
                cr.arc(x + r, y + rh - r, r, 0.5 * PI, PI);
                cr.close_path();
                let _ = cr.stroke();
                cr.move_to(8.0, 4.4);
                cr.line_to(8.0, 7.2);
                let _ = cr.stroke();
            }
            "gyro" => {
                // Gyroscope reticle
                cr.arc(8.0, 8.0, 5.0, 0.0, 2.0 * PI);
                let _ = cr.stroke();
                cr.move_to(8.0, 1.4);
                cr.line_to(8.0, 4.2);
                cr.move_to(8.0, 11.8);
                cr.line_to(8.0, 14.6);
                cr.move_to(1.4, 8.0);
                cr.line_to(4.2, 8.0);
                cr.move_to(11.8, 8.0);
                cr.line_to(14.6, 8.0);
                let _ = cr.stroke();
                cr.arc(8.0, 8.0, 1.3, 0.0, 2.0 * PI);
                let _ = cr.fill();
            }
            "led" => {
                // Lightbar glow sun
                cr.arc(8.0, 8.0, 2.8, 0.0, 2.0 * PI);
                let _ = cr.stroke();
                for k in 0..8 {
                    let a = (k as f64) * PI / 4.0;
                    cr.move_to(8.0 + a.cos() * 4.8, 8.0 + a.sin() * 4.8);
                    cr.line_to(8.0 + a.cos() * 6.4, 8.0 + a.sin() * 6.4);
                }
                let _ = cr.stroke();
            }
            "paused" => {
                // Dual pause bars
                cr.move_to(5.4, 3.4);
                cr.line_to(5.4, 12.6);
                cr.move_to(10.6, 3.4);
                cr.line_to(10.6, 12.6);
                cr.set_line_width(2.2);
                let _ = cr.stroke();
            }
            _ => {
                // Mapping gamepad badge (D-pad + face buttons)
                let (x, y, rw, rh, r) = (1.6, 3.6, 12.8, 8.8, 3.6);
                cr.new_path();
                cr.arc(x + r, y + r, r, PI, 1.5 * PI);
                cr.arc(x + rw - r, y + r, r, 1.5 * PI, 2.0 * PI);
                cr.arc(x + rw - r, y + rh - r, r, 0.0, 0.5 * PI);
                cr.arc(x + r, y + rh - r, r, 0.5 * PI, PI);
                cr.close_path();
                let _ = cr.stroke();
                // Mini left cross
                cr.move_to(5.2, 6.4);
                cr.line_to(5.2, 9.6);
                cr.move_to(3.6, 8.0);
                cr.line_to(6.8, 8.0);
                cr.set_line_width(1.35);
                let _ = cr.stroke();
                // Two right face dots
                cr.arc(10.2, 8.7, 0.9, 0.0, 2.0 * PI);
                let _ = cr.fill();
                cr.arc(11.9, 7.2, 0.9, 0.0, 2.0 * PI);
                let _ = cr.fill();
            }
        }
        cr.restore().ok();
    });
    area
}

/* =========================================================
RESTRAINED MINERAL GLASS RADIAL WHEEL CANVAS (436×436)
========================================================= */

pub type Rgb = (f64, f64, f64);

#[derive(Clone, Copy, Debug)]
pub struct MineralPalette {
    pub accent: Rgb,
    pub deep: Rgb,
    pub mid: Rgb,
}

/// Restrained mineral palette per sector: accent, deep velvet, mid velvet
pub fn mineral_sector_colors(idx: usize) -> MineralPalette {
    match idx {
        // Xbox 360: Pine Sage
        0 => MineralPalette {
            accent: (0.345, 0.725, 0.545),
            deep: (0.122, 0.259, 0.204),
            mid: (0.184, 0.420, 0.3176),
        },
        // Native Direct: Glacier Teal
        1 => MineralPalette {
            accent: (0.349, 0.698, 0.769),
            deep: (0.114, 0.235, 0.278),
            mid: (0.173, 0.376, 0.439),
        },
        // Virtual DS5: Studio Cobalt
        2 => MineralPalette {
            accent: (0.482, 0.608, 0.902),
            deep: (0.141, 0.196, 0.329),
            mid: (0.231, 0.325, 0.541),
        },
        // Keyboard + Mouse: Brushed Champagne
        3 => MineralPalette {
            accent: (0.812, 0.635, 0.369),
            deep: (0.271, 0.208, 0.118),
            mid: (0.439, 0.329, 0.173),
        },
        // Virtual DS4: Dusty Rose
        _ => MineralPalette {
            accent: (0.812, 0.455, 0.557),
            deep: (0.271, 0.137, 0.188),
            mid: (0.451, 0.220, 0.302),
        },
    }
}

pub fn mineral_hex_and_rgb(idx: usize) -> (&'static str, &'static str) {
    match idx {
        0 => ("#58B98B", "88, 185, 139"),
        1 => ("#59B2C4", "89, 178, 196"),
        2 => ("#7B9BE6", "123, 155, 230"),
        3 => ("#CFA25E", "207, 162, 94"),
        _ => ("#CF748E", "207, 116, 142"),
    }
}

#[derive(Clone, Debug)]
pub struct RadialState {
    pub active_idx: usize,
    pub focused_idx: usize,
    pub stick_tx: f64,
    pub stick_ty: f64,
    pub stick_x: f64,
    pub stick_y: f64,
    pub focus: [f64; 5],
    pub profile_name: String,
    pub english: bool,
    pub online: bool,
    pub last_tick: Instant,
}

impl Default for RadialState {
    fn default() -> Self {
        let mut focus = [0.0; 5];
        focus[2] = 1.0;
        let a = (54.0_f64).to_radians();
        Self {
            active_idx: 2,
            focused_idx: 2,
            stick_tx: a.cos() * 0.85,
            stick_ty: a.sin() * 0.85,
            stick_x: a.cos() * 0.85,
            stick_y: a.sin() * 0.85,
            focus,
            profile_name: "全局默认".into(),
            english: false,
            online: true,
            last_tick: Instant::now(),
        }
    }
}

impl RadialState {
    pub fn sector_index_for_mode(key: &str) -> usize {
        ARC_MODES.iter().position(|m| m.key == key).unwrap_or(1)
    }

    pub fn set_stick_from_sector(&mut self, idx: usize) {
        self.focused_idx = idx.min(4);
        let ang = (-90.0 + self.focused_idx as f64 * 72.0).to_radians();
        self.stick_tx = ang.cos() * 0.85;
        self.stick_ty = ang.sin() * 0.85;
    }

    pub fn set_analog_stick(&mut self, angle_deg: f64, magnitude: f64) {
        let a = angle_deg.to_radians();
        let mag = magnitude.clamp(0.0, 1.0);
        self.stick_tx = a.cos() * mag;
        self.stick_ty = a.sin() * mag;
        if mag > 0.25 {
            let mut rel = (angle_deg + 90.0 + 36.0) % 360.0;
            if rel < 0.0 {
                rel += 360.0;
            }
            self.focused_idx = ((rel / 72.0).floor() as usize) % 5;
        }
    }

    pub fn step(&mut self, now: Instant) {
        let dt = now
            .duration_since(self.last_tick)
            .as_secs_f64()
            .clamp(0.001, 0.05);
        self.last_tick = now;
        let k = (dt * 14.0).min(1.0);
        self.stick_x += (self.stick_tx - self.stick_x) * k;
        self.stick_y += (self.stick_ty - self.stick_y) * k;
        for (i, f) in self.focus.iter_mut().enumerate() {
            let tgt = if i == self.focused_idx { 1.0 } else { 0.0 };
            *f += (tgt - *f) * k;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_rounded_wedge(
    cr: &gtk4::cairo::Context,
    cx: f64,
    cy: f64,
    r_in: f64,
    r_out: f64,
    a0: f64,
    a1: f64,
    cr_r: f64,
) {
    let d_in = (cr_r / r_in).min((a1 - a0) * 0.26);
    let d_out = (cr_r / r_out).min((a1 - a0) * 0.26);
    let x1 = cx + (r_in + cr_r) * a0.cos();
    let y1 = cy + (r_in + cr_r) * a0.sin();
    let x2 = cx + (r_out - cr_r) * a0.cos();
    let y2 = cy + (r_out - cr_r) * a0.sin();
    let x3 = cx + r_out * (a0 + d_out).cos();
    let y3 = cy + r_out * (a0 + d_out).sin();
    let x5 = cx + (r_out - cr_r) * a1.cos();
    let y5 = cy + (r_out - cr_r) * a1.sin();
    let x6 = cx + (r_in + cr_r) * a1.cos();
    let y6 = cy + (r_in + cr_r) * a1.sin();
    let x7 = cx + r_in * (a1 - d_in).cos();
    let y7 = cy + r_in * (a1 - d_in).sin();

    cr.new_path();
    cr.move_to(x1, y1);
    cr.line_to(x2, y2);
    cr.curve_to(
        cx + r_out * a0.cos(),
        cy + r_out * a0.sin(),
        cx + r_out * a0.cos(),
        cy + r_out * a0.sin(),
        x3,
        y3,
    );
    cr.arc(cx, cy, r_out, a0 + d_out, a1 - d_out);
    cr.curve_to(
        cx + r_out * a1.cos(),
        cy + r_out * a1.sin(),
        cx + r_out * a1.cos(),
        cy + r_out * a1.sin(),
        x5,
        y5,
    );
    cr.line_to(x6, y6);
    cr.curve_to(
        cx + r_in * a1.cos(),
        cy + r_in * a1.sin(),
        cx + r_in * a1.cos(),
        cy + r_in * a1.sin(),
        x7,
        y7,
    );
    cr.arc_negative(cx, cy, r_in, a1 - d_in, a0 + d_in);
    cr.curve_to(
        cx + r_in * a0.cos(),
        cy + r_in * a0.sin(),
        cx + r_in * a0.cos(),
        cy + r_in * a0.sin(),
        x1,
        y1,
    );
    cr.close_path();
}

fn draw_sector_glyph(
    cr: &gtk4::cairo::Context,
    idx: usize,
    gx: f64,
    gy: f64,
    sc: f64,
    col: (f64, f64, f64),
) {
    cr.save().ok();
    cr.translate(gx, gy);
    cr.scale(sc, sc);
    cr.set_source_rgb(col.0, col.1, col.2);
    cr.set_line_width(2.2);
    cr.set_line_cap(gtk4::cairo::LineCap::Round);
    cr.set_line_join(gtk4::cairo::LineJoin::Round);
    match idx {
        0 => {
            // A (Xbox)
            cr.move_to(-6.0, 6.5);
            cr.line_to(0.0, -7.0);
            cr.line_to(6.0, 6.5);
            cr.move_to(-3.8, 2.2);
            cr.line_to(3.8, 2.2);
            let _ = cr.stroke();
        }
        1 => {
            // ◎ (Direct)
            cr.arc(0.0, 0.0, 7.0, 0.0, 2.0 * PI);
            let _ = cr.stroke();
            cr.arc(0.0, 0.0, 2.4, 0.0, 2.0 * PI);
            let _ = cr.fill();
        }
        2 => {
            // △ (DS5)
            cr.move_to(0.0, -7.2);
            cr.line_to(7.0, 5.5);
            cr.line_to(-7.0, 5.5);
            cr.close_path();
            let _ = cr.stroke();
        }
        3 => {
            // K (Keyboard)
            cr.move_to(-4.5, -6.8);
            cr.line_to(-4.5, 6.8);
            cr.move_to(5.0, -6.8);
            cr.line_to(-4.0, 0.4);
            cr.line_to(5.2, 6.8);
            let _ = cr.stroke();
        }
        _ => {
            // ○ (DS4)
            cr.arc(0.0, 0.0, 6.8, 0.0, 2.0 * PI);
            let _ = cr.stroke();
        }
    }
    cr.restore().ok();
}

/// Builds the 436×436 Transparent Restrained Mineral Glass Radial Wheel (Style 1, 760px HUD).
pub fn build_radial_canvas(state: Rc<RefCell<RadialState>>) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width(436);
    area.set_content_height(436);

    let st_draw = state.clone();
    area.set_draw_func(move |_a, cr, w, h| {
        let s = st_draw.borrow();
        let cx = w as f64 / 2.0;
        let cy = h as f64 / 2.0;
        let fm = &ARC_MODES[s.focused_idx];
        let fm_c = mineral_sector_colors(s.focused_idx).accent;

        // 1. Five translucent smoked-glass wedges with anodized muted mineral velvet focus
        let gap_rad = (5.4_f64).to_radians();
        let sector_span = (72.0_f64).to_radians();
        for (i, &focus_w) in s.focus.iter().enumerate().take(ARC_MODES.len()) {
            let f = focus_w.clamp(0.0, 1.0);
            let mp = mineral_sector_colors(i);
            let (mc, mdeep, mmid) = (mp.accent, mp.deep, mp.mid);
            let mid = (-90.0 + i as f64 * 72.0).to_radians();
            let a0 = mid - sector_span / 2.0 + gap_rad / 2.0;
            let a1 = mid + sector_span / 2.0 - gap_rad / 2.0;
            let r_in = 88.0 + f * 4.5;
            let r_out = 176.0 + f * 15.0;

            draw_rounded_wedge(cr, cx, cy, r_in, r_out, a0, a1, 14.0);
            // Smoked translucent obsidian glass base (100% transparent exterior!)
            cr.set_source_rgba(0.063, 0.071, 0.098, 0.80);
            let _ = cr.fill_preserve();

            // Restrained anodized mineral velvet linear gradient when focused
            if f > 0.02 {
                let grad = gtk4::cairo::LinearGradient::new(
                    cx + mid.cos() * r_in,
                    cy + mid.sin() * r_in,
                    cx + mid.cos() * r_out,
                    cy + mid.sin() * r_out,
                );
                grad.add_color_stop_rgba(0.0, mdeep.0, mdeep.1, mdeep.2, f * 0.92);
                grad.add_color_stop_rgba(1.0, mmid.0, mmid.1, mmid.2, f * 0.92);
                let _ = cr.set_source(&grad);
                let _ = cr.fill_preserve();
            }

            if f > 0.08 {
                cr.set_source_rgba(mc.0, mc.1, mc.2, 0.35 + f * 0.55);
                cr.set_line_width(1.65);
            } else {
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.12);
                cr.set_line_width(1.15);
            }
            let _ = cr.stroke();

            // Crisp geometric mode glyph (mineral color idle -> warm white focused)
            let gr = (r_in + r_out) * 0.5;
            let gx = cx + mid.cos() * gr;
            let gy = cy + mid.sin() * gr;
            let gcol = lerp_rgb(mc, (0.961, 0.965, 0.980), f);
            draw_sector_glyph(cr, i, gx, gy, 2.35 + f * 0.32, gcol);
        }

        // 2. Center Floating Smoked-Glass Hub Circle (r = 79)
        let hub_r = 79.0;
        cr.arc(cx, cy, hub_r, 0.0, 2.0 * PI);
        cr.set_source_rgba(0.059, 0.067, 0.090, 0.88);
        let _ = cr.fill_preserve();
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.13);
        cr.set_line_width(1.3);
        let _ = cr.stroke();

        // 3. Continuous 360° Stick-Tracking Mineral Arc hugging hub rim (ZERO neon blur!)
        let mag = s.stick_x.hypot(s.stick_y).clamp(0.0, 1.0);
        if mag > 0.08 {
            let stick_a = s.stick_y.atan2(s.stick_x);
            let half_span = (22.0 + 10.0 * mag).to_radians();
            cr.set_line_cap(gtk4::cairo::LineCap::Round);
            cr.set_line_width(3.6);
            cr.set_source_rgba(fm_c.0, fm_c.1, fm_c.2, (0.45 + 0.55 * mag).min(1.0));
            cr.arc(
                cx,
                cy,
                hub_r + 1.5,
                stick_a - half_span,
                stick_a + half_span,
            );
            let _ = cr.stroke();
        }

        // 4. Center Hub Content: Mineral dot (with subtle stick parallax) + Bold Mode Title + Profile
        cr.arc(
            cx + s.stick_x * 3.0,
            cy - 28.0 + s.stick_y * 3.0,
            5.0,
            0.0,
            2.0 * PI,
        );
        cr.set_source_rgb(fm_c.0, fm_c.1, fm_c.2);
        let _ = cr.fill();

        let mode_title = if !s.online {
            if s.english { "Scanning" } else { "寻航中" }
        } else if s.english {
            fm.en
        } else {
            fm.zh
        };
        cr.select_font_face(
            "sans-serif",
            gtk4::cairo::FontSlant::Normal,
            gtk4::cairo::FontWeight::Bold,
        );
        cr.set_font_size(20.0);
        if let Ok(ext) = cr.text_extents(mode_title) {
            cr.set_source_rgb(0.949, 0.957, 0.973);
            cr.move_to(cx - ext.width() / 2.0 - ext.x_bearing(), cy + 8.0);
            let _ = cr.show_text(mode_title);
        }

        cr.select_font_face(
            "sans-serif",
            gtk4::cairo::FontSlant::Normal,
            gtk4::cairo::FontWeight::Normal,
        );
        cr.set_font_size(12.5);
        if let Ok(ext) = cr.text_extents(&s.profile_name) {
            cr.set_source_rgb(fm_c.0, fm_c.1, fm_c.2);
            cr.move_to(cx - ext.width() / 2.0 - ext.x_bearing(), cy + 33.0);
            let _ = cr.show_text(&s.profile_name);
        }
    });

    area.add_tick_callback(move |widget, _| {
        state.borrow_mut().step(Instant::now());
        widget.queue_draw();
        glib::ControlFlow::Continue
    });

    area
}

/* =========================================================
STICK CURVE / TRIGGER GRAPH / HARDWARE TEST TELEMETRY
========================================================= */

#[derive(Clone, Debug)]
pub struct StickCurveState {
    pub exponent: f64,
    pub deadzone: f64,
    pub anti_deadzone: f64,
    pub outer_deadzone: f64,
    pub accent: (f64, f64, f64),
}

impl Default for StickCurveState {
    fn default() -> Self {
        Self {
            exponent: 1.0,
            deadzone: 0.05,
            anti_deadzone: 0.0,
            outer_deadzone: 0.0,
            accent: (0.557, 0.663, 0.941),
        }
    }
}

fn eval_curve(x: f64, st: &StickCurveState) -> f64 {
    if x <= st.deadzone {
        return 0.0;
    }
    let ceil = (1.0 - st.outer_deadzone.clamp(0.0, 0.5)).max(st.deadzone + 0.01);
    let norm = ((x - st.deadzone) / (ceil - st.deadzone)).clamp(0.0, 1.0);
    let curved = norm.powf(st.exponent.clamp(0.3, 4.0));
    let adz = st.anti_deadzone.clamp(0.0, 0.9);
    (adz + (1.0 - adz) * curved).clamp(0.0, 1.0)
}

pub fn build_curve_graph(state: Rc<RefCell<StickCurveState>>) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_height(104);
    area.set_hexpand(true);
    area.set_draw_func(move |_area, cr, w, h| {
        let st = state.borrow();
        let pad = 12.0;
        let gw = (w as f64 - pad * 2.0).max(20.0);
        let gh = (h as f64 - pad * 2.0).max(20.0);

        cr.set_source_rgb(0.085, 0.092, 0.115);
        cr.rectangle(0.0, 0.0, w as f64, h as f64);
        let _ = cr.fill();

        // Nothing dot-matrix grid
        cr.set_source_rgba(0.65, 0.68, 0.76, 0.20);
        let mut gx = pad;
        while gx <= pad + gw {
            let mut gy = pad;
            while gy <= pad + gh {
                cr.arc(gx, gy, 0.9, 0.0, 2.0 * PI);
                let _ = cr.fill();
                gy += 11.0;
            }
            gx += 11.0;
        }

        // Linear diagonal reference
        cr.set_source_rgba(0.65, 0.68, 0.76, 0.22);
        cr.set_line_width(1.0);
        cr.move_to(pad, pad + gh);
        cr.line_to(pad + gw, pad);
        let _ = cr.stroke();

        // Deadzone tint
        let dz_w = st.deadzone.clamp(0.0, 0.9) * gw;
        if dz_w > 0.5 {
            cr.set_source_rgba(st.accent.0, st.accent.1, st.accent.2, 0.14);
            cr.rectangle(pad, pad, dz_w, gh);
            let _ = cr.fill();
        }

        // Active response curve
        cr.set_source_rgb(st.accent.0, st.accent.1, st.accent.2);
        cr.set_line_width(2.2);
        for i in 0..=80 {
            let t = i as f64 / 80.0;
            let y = eval_curve(t, &st);
            let px = pad + t * gw;
            let py = pad + (1.0 - y) * gh;
            if i == 0 {
                cr.move_to(px, py);
            } else {
                cr.line_to(px, py);
            }
        }
        let _ = cr.stroke();
    });
    area
}

#[derive(Clone, Debug)]
pub struct TriggerCurveState {
    pub mode: String,
    pub start: f64,
    pub end: f64,
    pub force: f64,
    pub end_force: f64,
    pub snap: f64,
    pub freq_hz: f64,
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
            accent: (0.557, 0.663, 0.941),
        }
    }
}

fn eval_trigger_force(pos: f64, st: &TriggerCurveState) -> f64 {
    let s = (st.start / 9.0).clamp(0.0, 0.95);
    let e = (st.end / 9.0).clamp((s + 0.08).min(0.99), 1.0);
    let f = (st.force / 8.0).clamp(0.0, 1.0);
    let ef = (st.end_force / 8.0).clamp(0.0, 1.0);
    let sn = (st.snap / 8.0).clamp(0.0, 1.0);
    match st.mode.as_str() {
        "Off" => 0.0,
        "Feedback" => {
            if pos < s {
                0.0
            } else {
                f
            }
        }
        "Weapon" => {
            if pos < s {
                0.0
            } else if pos <= e {
                let ramp = ((pos - s) / (e - s).max(0.05)).clamp(0.0, 1.0);
                (0.25 + 0.75 * ramp) * f
            } else {
                (f * 0.14).min(0.18)
            }
        }
        "Bow" => {
            if pos < s {
                0.0
            } else if pos <= e {
                let ramp = ((pos - s) / (e - s).max(0.05)).clamp(0.0, 1.0);
                (0.2 + 0.8 * ramp) * f
            } else {
                let tail = ((pos - e) / (1.0 - e).max(0.05)).clamp(0.0, 1.0);
                (sn * (1.0 - 0.35 * tail)).clamp(0.08, 1.0)
            }
        }
        "Vibration" | "Machine" => {
            if pos < s {
                0.0
            } else {
                let cycles = (st.freq_hz / 10.0).clamp(2.0, 12.0);
                let wave = 0.5 + 0.5 * ((pos - s) * cycles * 2.0 * PI).sin();
                (f * (0.45 + 0.55 * wave)).clamp(0.0, 1.0)
            }
        }
        "SlopeFeedback" => {
            if pos < s {
                0.0
            } else if pos <= e {
                let ramp = ((pos - s) / (e - s).max(0.05)).clamp(0.0, 1.0);
                lerp(f, ef, ramp)
            } else {
                ef
            }
        }
        "Galloping" => {
            if pos < s {
                0.0
            } else {
                let phase = ((pos - s) * 8.0).fract();
                if phase < 0.25 || (0.42..0.60).contains(&phase) {
                    f
                } else {
                    f * 0.18
                }
            }
        }
        _ => {
            if pos < s {
                0.0
            } else {
                f
            }
        }
    }
}

pub fn build_trigger_graph(state: Rc<RefCell<TriggerCurveState>>) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_height(92);
    area.set_hexpand(true);
    area.set_draw_func(move |_area, cr, w, h| {
        let st = state.borrow();
        let pad_l = 12.0;
        let pad_r = 12.0;
        let pad_t = 16.0;
        let pad_b = 14.0;
        let gw = (w as f64 - pad_l - pad_r).max(24.0);
        let gh = (h as f64 - pad_t - pad_b).max(24.0);
        let (ar, ag, ab) = st.accent;

        cr.set_source_rgb(0.085, 0.092, 0.115);
        cr.rectangle(0.0, 0.0, w as f64, h as f64);
        let _ = cr.fill();

        // Dotted matrix background
        cr.set_source_rgba(0.65, 0.68, 0.76, 0.20);
        let mut gx = pad_l;
        while gx <= pad_l + gw {
            let mut gy = pad_t;
            while gy <= pad_t + gh {
                cr.arc(gx, gy, 0.9, 0.0, 2.0 * PI);
                let _ = cr.fill();
                gy += 11.0;
            }
            gx += 11.0;
        }

        // Fill under force curve
        cr.move_to(pad_l, pad_t + gh);
        for i in 0..=96 {
            let pos = i as f64 / 96.0;
            let force = eval_trigger_force(pos, &st);
            cr.line_to(pad_l + pos * gw, pad_t + (1.0 - force) * gh);
        }
        cr.line_to(pad_l + gw, pad_t + gh);
        cr.close_path();
        cr.set_source_rgba(ar, ag, ab, 0.16);
        let _ = cr.fill();

        // Stroke force curve
        cr.set_source_rgb(ar, ag, ab);
        cr.set_line_width(2.0);
        for i in 0..=96 {
            let pos = i as f64 / 96.0;
            let force = eval_trigger_force(pos, &st);
            let px = pad_l + pos * gw;
            let py = pad_t + (1.0 - force) * gh;
            if i == 0 {
                cr.move_to(px, py);
            } else {
                cr.line_to(px, py);
            }
        }
        let _ = cr.stroke();

        // Corner header badge
        cr.select_font_face(
            "monospace",
            gtk4::cairo::FontSlant::Normal,
            gtk4::cairo::FontWeight::Bold,
        );
        cr.set_font_size(9.5);
        cr.set_source_rgba(0.76, 0.80, 0.86, 0.85);
        cr.move_to(pad_l, 11.0);
        let _ = cr.show_text(&format!("{} · {}", st.side_label, st.mode));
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
    pub l_err_sum: f64,
    pub l_err_n: u32,
    pub r_err_sum: f64,
    pub r_err_n: u32,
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
            accent: (0.557, 0.663, 0.941),
            l_err_sum: 0.0,
            l_err_n: 0,
            r_err_sum: 0.0,
            r_err_n: 0,
        }
    }
}

impl PadTelemetry {
    #[allow(clippy::too_many_arguments)]
    pub fn record_sample(
        &mut self,
        lx: f64,
        ly: f64,
        rx: f64,
        ry: f64,
        l2: f64,
        r2: f64,
        buttons: u32,
    ) {
        self.lx = lx;
        self.ly = ly;
        self.rx = rx;
        self.ry = ry;
        self.l2 = l2;
        self.r2 = r2;
        self.buttons = buttons;
        let lm = ((lx - 128.0) / 128.0).hypot((ly - 128.0) / 128.0);
        if lm > 0.85 {
            self.l_err_sum += (lm - 1.0).abs();
            self.l_err_n = self.l_err_n.saturating_add(1);
        }
        let rm = ((rx - 128.0) / 128.0).hypot((ry - 128.0) / 128.0);
        if rm > 0.85 {
            self.r_err_sum += (rm - 1.0).abs();
            self.r_err_n = self.r_err_n.saturating_add(1);
        }
    }

    pub fn circularity_summary(&self) -> String {
        let le = if self.l_err_n > 0 {
            format!("{:.1}%", (self.l_err_sum / self.l_err_n as f64) * 100.0)
        } else {
            "--".into()
        };
        let re = if self.r_err_n > 0 {
            format!("{:.1}%", (self.r_err_sum / self.r_err_n as f64) * 100.0)
        } else {
            "--".into()
        };
        format!("圆度 L:{le} R:{re}")
    }
}

/// Interactive Cairo DualSense controller telemetry map for Hardware Testing.
pub fn build_controller_map(tel: Rc<RefCell<PadTelemetry>>) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_height(132);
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

        for (bx, bit) in [(48.0, 8u32), (218.0, 9u32)] {
            if pressed(bit) {
                cr.set_source_rgb(ar, ag, ab);
            } else {
                cr.set_source_rgb(0.20, 0.21, 0.24);
            }
            cr.rectangle(bx, 22.0, 54.0, 8.0);
            let _ = cr.fill();
        }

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

        if pressed(17) {
            cr.set_source_rgba(ar, ag, ab, 0.35);
        } else {
            cr.set_source_rgb(0.11, 0.115, 0.135);
        }
        cr.rectangle(116.0, 38.0, 88.0, 34.0);
        let _ = cr.fill();
        cr.set_source_rgb(ar, ag, ab);
        cr.set_line_width(2.2);
        cr.move_to(114.0, 39.0);
        cr.line_to(117.0, 71.0);
        cr.move_to(206.0, 39.0);
        cr.line_to(203.0, 71.0);
        let _ = cr.stroke();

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
