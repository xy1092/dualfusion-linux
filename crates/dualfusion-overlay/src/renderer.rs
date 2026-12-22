//! One transparent, premultiplied RGBA scene for both compositors and PNG.
mod paths;
#[cfg(test)]
mod tests;
use crate::Result;
use dualfusion_ipc::{ControllerModel, OutputMode, SliderTarget};
use paths::*;
use tiny_skia::{Path, PathBuilder, Pixmap, Transform};

const WHITE: Rgb = 0xffffff;
const INK: Rgb = 0x09101e;
const DIM: Rgb = 0x9caec7;
const SLATE: Rgb = 0x64748b;
const EMERALD: Rgb = 0x10b981;
const CYAN: Rgb = 0x38bdf8;
const INDIGO: Rgb = 0x6366f1;
const AMBER: Rgb = 0xf59e0b;
const CORAL: Rgb = 0xf43f5e;
const CENTER: Pos = (386.0, 320.0);
pub const MODES: [OutputMode; 5] = [
    OutputMode::Xbox360,
    OutputMode::Direct,
    OutputMode::VirtualDs5,
    OutputMode::Keyboard,
    OutputMode::Ds4,
];

fn token(mode: OutputMode) -> (Rgb, &'static str) {
    match mode {
        OutputMode::Xbox360 => (EMERALD, "XBOX 360"),
        OutputMode::Direct => (CYAN, "DIRECT"),
        OutputMode::VirtualDs5 => (INDIGO, "DS5"),
        OutputMode::Keyboard => (AMBER, "KEYBOARD"),
        OutputMode::Ds4 => (CORAL, "DS4"),
    }
}
pub fn angle(i: usize) -> f32 {
    i as f32 * 72.0 - 90.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size(pub u32, pub u32);
impl Size {
    pub const FULL: Self = Self(840, 640);
    pub const TOAST: Self = Self(336, 104);
    pub fn fit(self, screen: Self) -> Self {
        let scale = (screen.0 as f32 / self.0 as f32)
            .min(screen.1 as f32 / self.1 as f32)
            .min(1.0);
        Self(
            ((self.0 as f32 * scale) as u32).max(1),
            ((self.1 as f32 * scale) as u32).max(1),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub model: ControllerModel,
    pub mode: OutputMode,
    pub selected: Option<OutputMode>,
    pub pop: [f32; 5],
    pub angle: f32,
    pub magnitude: f32,
    pub slider: f32,
    pub target: SliderTarget,
    pub battery: Option<u8>,
    pub charging: bool,
    pub paused: bool,
    pub hidden_pad: bool,
    pub wheel_alpha: f32,
    pub hud_enabled: bool,
    pub toast_alpha: f32,
    pub iris: f32,
    pub notice: Notice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    Mode,
    Profile,
    Battery,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            model: ControllerModel::None,
            mode: OutputMode::Direct,
            selected: None,
            pop: [0.0; 5],
            angle: 0.0,
            magnitude: 0.0,
            slider: 0.0,
            target: SliderTarget::Rumble,
            battery: None,
            charging: false,
            paused: false,
            hidden_pad: false,
            wheel_alpha: 0.0,
            hud_enabled: false, // Wait for settings on every new connection.
            toast_alpha: 0.0,
            iris: 0.0,
            notice: Notice::Mode,
        }
    }
}

impl Frame {
    pub fn demo(mode: OutputMode) -> Self {
        let index = MODES.iter().position(|&m| m == mode).unwrap();
        let mut pop = [0.0; 5];
        pop[index] = 1.0;
        Self {
            model: ControllerModel::DualSense,
            mode,
            selected: Some(mode),
            pop,
            angle: angle(index),
            magnitude: 1.0,
            slider: 0.72,
            battery: Some(84),
            wheel_alpha: 1.0,
            hud_enabled: true,
            toast_alpha: 1.0,
            iris: 0.86,
            ..Default::default()
        }
    }
    pub fn size(&self) -> Size {
        if self.wheel_alpha > 0.0 {
            Size::FULL
        } else {
            Size::TOAST
        }
    }
    pub fn visible(&self) -> bool {
        self.wheel_alpha > 0.0 || (self.hud_enabled && self.toast_alpha > 0.0)
    }
}

fn glyph(c: &mut Canvas, mode: OutputMode, at: Pos, r: f32, col: Rgb) {
    let point = |x: f32, y: f32| (at.0 + r * x, at.1 + r * y);
    let w = r * 0.23;
    match mode {
        OutputMode::Xbox360 => {
            c.segment(
                &[
                    point(-0.82, 0.87),
                    point(-0.04, -0.89),
                    point(0.04, -0.89),
                    point(0.82, 0.87),
                ],
                w,
                col,
            );
            c.segment(&[point(-0.52, 0.24), point(0.52, 0.24)], w, col);
        }
        OutputMode::Direct => {
            c.stroke(&circle(at, r * 0.88), w, col, 255);
            c.fill(&circle(at, r * 0.32), col, 255);
        }
        OutputMode::VirtualDs5 => {
            let top = point(0.0, -0.92);
            c.segment(&[top, point(0.98, 0.75), point(-0.98, 0.75), top], w, col);
        }
        OutputMode::Keyboard => {
            c.segment(&[point(-0.63, -0.86), point(-0.63, 0.86)], w, col);
            c.segment(&[point(-0.63, 0.32), point(0.69, -0.86)], w, col);
            c.segment(&[point(-0.16, -0.1), point(0.72, 0.86)], w, col);
        }
        OutputMode::Ds4 => c.stroke(&circle(at, 0.88 * r), w, col, 255),
    }
}

fn controller(c: &mut Canvas, (x, y): Pos, s: f32, col: Rgb) {
    let mut p = PathBuilder::new();
    p.move_to(x - 15.0 * s, y - 9.0 * s);
    p.cubic_to(
        x - 21.0 * s,
        y - 7.0 * s,
        x - 25.0 * s,
        y + 14.0 * s,
        x - 18.0 * s,
        y + 13.0 * s,
    );
    p.line_to(x - 10.0 * s, y + 6.0 * s);
    p.line_to(x + 10.0 * s, y + 6.0 * s);
    p.line_to(x + 18.0 * s, y + 13.0 * s);
    p.cubic_to(
        x + 25.0 * s,
        y + 14.0 * s,
        x + 21.0 * s,
        y - 7.0 * s,
        x + 15.0 * s,
        y - 9.0 * s,
    );
    p.quad_to(x + 10.0 * s, y - 12.0 * s, x + 6.0 * s, y - 9.0 * s);
    p.line_to(x - 6.0 * s, y - 9.0 * s);
    p.quad_to(x - 10.0 * s, y - 12.0 * s, x - 15.0 * s, y - 9.0 * s);
    p.close();
    c.stroke(&p.finish().unwrap(), 2.8 * s, col, 255);
    c.segment(
        &[(x - s * 15.0, y - s * 2.0), (x - s * 7.0, y - s * 2.0)],
        s * 2.2,
        col,
    );
    c.segment(
        &[(x - s * 11.0, y - s * 6.0), (x - s * 11.0, y + s * 2.0)],
        s * 2.2,
        col,
    );
    for (dx, dy) in [(9.0, 0.0), (14.0, -4.0)] {
        c.fill(&circle((x + dx * s, y + dy * s), s * 1.7), col, 255);
    }
}

fn sector(center: Pos, heading: f32) -> Path {
    let mut path = PathBuilder::new();
    let lo = heading - 36.0;
    let hi = heading + 36.0;
    arc(&mut path, center, 197.0, lo + 1.0, hi - 1.0, true);
    arc(&mut path, center, 108.0, hi - 1.9, lo + 1.9, false);
    path.close();
    path.finish().unwrap()
}

fn wheel(c: &mut Canvas, f: &Frame) {
    let (x, y) = CENTER;
    let active = f.selected.unwrap_or(f.mode);
    let (accent, name) = token(active);
    let base = circle(CENTER, 207.0);
    c.stroke(&base, 13.0, 0x030917, 50);
    c.fill(&base, 0x080f1d, 249);
    c.stroke(&base, 1.8, 0x526780, 230);
    for (i, mode) in MODES.into_iter().enumerate() {
        let heading = angle(i);
        let pop = f.pop[i];
        let off = polar(CENTER, 12.0 * pop, heading);
        let (hue, caption) = token(mode);
        let hue = if f.paused { SLATE } else { hue };
        let path = sector(off, heading);
        let outer = polar(off, 197.0, heading);
        let inner = polar(off, 98.0, heading);
        let bright = mix(mix(0x111c30, hue, 0.42), hue, pop);
        let dark = mix(mix(INK, hue, 0.13), mix(INK, hue, 0.64), pop);
        if pop > 0.05 {
            c.stroke(&path, 10.0, hue, (52.0 * pop) as u8);
        }
        c.gradient(&path, outer, inner, bright, dark);
        c.stroke(&path, 1.5 + pop, hue, 145 + (pop * 110.0) as u8);
        c.sweep(off, 190.0, (heading - 31.0, heading + 31.0), 3.5, hue);
        if pop > 0.05 {
            c.sweep(
                off,
                195.0,
                (heading - 11.0, heading + 11.0),
                2.0,
                mix(hue, WHITE, pop * 0.72),
            );
        }
        // Keep horizontal labels inside the curved outer rim of the two
        // lower wedges; their far corner would otherwise touch the arc.
        let (gx, gy) = polar(off, if matches!(i, 2 | 3) { 139.0 } else { 151.0 }, heading);
        glyph(
            c,
            mode,
            (gx, gy - if matches!(i, 2 | 3) { 5.0 } else { 9.0 }),
            17.0 + 1.6 * pop,
            WHITE,
        );
        c.text(
            (gx, gy + if matches!(i, 2 | 3) { 18.0 } else { 21.0 }),
            caption,
            9.3,
            mix(WHITE, hue, 0.15 * (1.0 - pop)),
        );
    }
    let hub = circle(CENTER, 96.0);
    c.gradient(&hub, (x, y - 94.0), (x, y + 94.0), 0x19263a, 0x0a1020);
    c.stroke(&hub, 1.5, 0x435369, 255);
    for i in 0..60 {
        let a = i as f32 * 6.0;
        let long = i % 12 == 9;
        c.segment(
            &[
                polar(CENTER, if long { 96.0 } else { 99.0 }, a),
                polar(CENTER, 102.0, a),
            ],
            if long { 2.0 } else { 1.0 },
            if long { WHITE } else { 0x435269 },
        );
    }
    let hue = if f.paused { SLATE } else { accent };
    if f.magnitude > 0.01 {
        let a = f.angle;
        let span = 7.0 + 18.0 * f.magnitude;
        c.sweep(CENTER, 101.0, (a - span, a + span), 5.0, hue);
        c.fill(&circle(polar(CENTER, 101.0, a), 4.5), WHITE, 255);
        let tip = polar(CENTER, 90.0, a);
        c.fill(
            &line(&[
                tip,
                polar(CENTER, 82.0, a - 4.5),
                polar(CENTER, 82.0, a + 4.5),
                tip,
            ]),
            hue,
            255,
        );
    }
    if f.paused {
        for dx in [-6.0, 6.0] {
            c.fill(
                &rounded((x + dx - 3.0, y - 45.0), 6.0, 22.0, 2.0),
                WHITE,
                255,
            );
        }
    } else {
        controller(c, (x, y - 35.0), 1.06, hue);
    }
    c.text(
        (x, y + 3.0),
        if f.paused { "PAUSED" } else { name },
        16.0,
        WHITE,
    );
    c.segment(&[(x - 24.0, y + 24.0), (x + 24.0, y + 24.0)], 2.0, hue);
    c.text(
        (x, y + 44.0),
        if f.selected.is_some() {
            "RELEASE"
        } else {
            "SELECT"
        },
        9.0,
        DIM,
    );
}

fn slider(c: &mut Canvas, f: &Frame) {
    let col = match f.target {
        SliderTarget::Rumble => CYAN,
        SliderTarget::SpeakerVol => EMERALD,
        SliderTarget::A2hGain => AMBER,
    };
    let x = 86.0;
    c.panel((24.0, 165.0), 124.0, 310.0, 28.0);
    let gain = f.target == SliderTarget::A2hGain;
    let caption = match f.target {
        SliderTarget::Rumble => "RUMBLE",
        SliderTarget::SpeakerVol => "SPEAKER",
        SliderTarget::A2hGain => "A2H GAIN",
    };
    c.text((x, 194.0), caption, 10.0, DIM);
    let v = f.slider.clamp(0.0, 1.0);
    let value = if gain {
        format!("{:.1}X", v * 4.0)
    } else {
        format!("{}%", (v * 100.0).round() as i32)
    };
    c.text((x, 226.0), &value, 19.0, WHITE);
    let pos = 412.0 - 152.0 * v;
    for i in 0..=10 {
        let y = 260.0 + 15.2 * i as f32;
        let len = if i % 5 == 0 { 11.0 } else { 5.0 };
        for dir in [-1.0, 1.0] {
            c.segment(
                &[(x + dir * 18.0, y), (x + dir * (18.0 + len), y)],
                1.8,
                if y >= pos { col } else { 0x455671 },
            );
        }
    }
    c.fill(&rounded((x - 6.0, 254.0), 12.0, 164.0, 6.0), 0x2b3951, 255);
    let rail = rounded((x - 6.0, pos - 6.0), 12.0, 418.0 - pos, 6.0);
    c.stroke(&rail, 10.0, col, 22);
    c.fill(&rail, col, 255);
    c.fill(&circle((x, pos), 12.0), INK, 255);
    c.stroke(&circle((x, pos), 10.0), 3.0, col, 255);
    c.fill(&circle((x, pos), 6.0), WHITE, 255);
    c.text((x, 447.0), "L", 10.0, WHITE);
    c.stroke(&circle((x, 447.0), 13.0), 1.6, SLATE, 255);
    for sign in [-1.0, 1.0] {
        let y = 447.0;
        let x = x + sign * 28.0;
        c.segment(
            &[
                (x - 4.0, y + sign * 2.0),
                (x, y - sign * 2.0),
                (x + 4.0, y + sign * 2.0),
            ],
            1.7,
            DIM,
        );
    }
}

fn actions(c: &mut Canvas, f: &Frame) {
    c.panel((624.0, 165.0), 194.0, 310.0, 28.0);
    let labels = [
        "REMAP",
        if f.paused { "RESUME" } else { "PAUSE" },
        if f.hidden_pad { "UNHIDE" } else { "HIDE" },
        "SAVE",
        "CLOSE",
    ];
    for (i, caption) in labels.into_iter().enumerate() {
        let y = 206.0 + i as f32 * 57.0;
        let x = 664.0;
        let col = [WHITE, EMERALD, 0xe696ff, 0x60a5fa, CORAL][i];
        if i > 0 {
            c.segment(&[(648.0, y - 28.5), (794.0, y - 28.5)], 1.0, 0x253249);
        }
        c.text((746.0, y), caption, 11.5, WHITE);
        if i == 0 {
            let badge = rounded((x - 20.0, y - 13.0), 40.0, 26.0, 8.0);
            c.fill(&badge, 0x202f45, 255);
            c.stroke(&badge, 1.5, SLATE, 255);
            c.text((x, y), "R1", 11.0, WHITE);
        } else {
            c.fill(&circle((x, y), 18.0), 0x202e42, 255);
            c.stroke(&circle((x, y), 18.0), 1.5, col, 132);
            match i {
                1 => glyph(c, OutputMode::VirtualDs5, (x, y), 9.5, col),
                2 => c.stroke(&rounded((x - 7.0, y - 7.0), 14.0, 14.0, 1.5), 2.5, col, 255),
                3 => {
                    for k in [-1.0, 1.0] {
                        c.segment(&[(x - 6.5, y - 6.5 * k), (x + 6.5, y + 6.5 * k)], 2.7, col);
                    }
                }
                _ => glyph(c, OutputMode::Ds4, (x, y), 9.0, col),
            }
        }
    }
}
fn battery_color(level: u8) -> Rgb {
    match level {
        0..=15 => CORAL,
        16..=30 => AMBER,
        _ => EMERALD,
    }
}
fn battery(c: &mut Canvas, f: &Frame) {
    let (x, y) = (CENTER.0, 581.0);
    let percent = f.battery.unwrap_or(0).min(100);
    let col = if f.battery.is_none() {
        SLATE
    } else {
        battery_color(percent)
    };
    c.panel((x - 161.0, y - 26.0), 322.0, 52.0, 26.0);
    c.stroke(
        &rounded((x - 136.0, y - 8.0), 27.0, 16.0, 4.0),
        2.0,
        col,
        255,
    );
    c.segment(&[(x - 105.0, y - 2.0), (x - 105.0, y + 2.0)], 2.4, col);
    if f.charging {
        c.segment(
            &[
                (x - 121.0, y - 5.0),
                (x - 126.0, y),
                (x - 119.0, y),
                (x - 124.0, y + 5.0),
            ],
            1.8,
            WHITE,
        );
    } else if percent > 0 {
        c.fill(
            &rounded((x - 133.0, y - 5.0), 0.21 * f32::from(percent), 10.0, 2.0),
            col,
            255,
        );
    }
    for i in 0..20 {
        let start = x - 84.0 + i as f32 * 8.0;
        let bar = rounded((start, y - 5.0), 5.5, 10.0, 1.8);
        c.fill(&bar, if i * 5 < percent { col } else { 0x334158 }, 255);
    }
    let label = if f.battery.is_some() {
        format!("{percent}%")
    } else {
        "--".into()
    };
    c.text((x + 110.0, y), &label, 12.0, WHITE);
}

fn toast(c: &mut Canvas, f: &Frame, center: Pos) {
    let (x, y) = center;
    c.panel((x - 152.0, y - 39.0), 304.0, 78.0, 39.0);
    let (input, highlight, device) = match f.model {
        ControllerModel::DualSense => (0x2563eb, 0x60a5fa, "DUALSENSE"),
        ControllerModel::DualSenseEdge => (0x9333ea, 0xc084fc, "EDGE"),
        ControllerModel::None => (SLATE, SLATE, "OFFLINE"),
    };
    let (output, mode) = token(f.mode);
    let waiting = f.model == ControllerModel::None;
    for (i, (col, light)) in [(input, highlight), (output, mix(output, WHITE, 0.32))]
        .into_iter()
        .enumerate()
    {
        let split = if f.paused { 6.0 } else { 0.0 };
        let sign = if i == 0 { -1.0 } else { 1.0 };
        let pos = (x - 110.0 + i as f32 * 57.0 + sign * split, y - sign * split);
        let col = if f.paused || waiting { SLATE } else { col };
        c.fill(&circle(pos, 27.0), INK, 255);
        c.stroke(
            &circle(pos, 27.0),
            2.0,
            if waiting { SLATE } else { 0x33425b },
            255,
        );
        if !waiting {
            c.fill(&circle(pos, 22.5), col, 255);
            if i == 0 {
                controller(c, pos, 0.74, WHITE);
            } else {
                glyph(c, f.mode, pos, 12.5, WHITE);
            }
            let progress = if i == 0 {
                f32::from(f.battery.unwrap_or(0)) / 100.0
            } else {
                f.iris
            };
            c.sweep(
                pos,
                27.0,
                (-90.0, -90.0 + progress * 360.0),
                2.8,
                if f.paused { SLATE } else { light },
            );
        }
    }
    let top = match f.notice {
        Notice::Mode => device,
        Notice::Battery => "LOW BATTERY",
        Notice::Profile => "PROFILE",
    };
    let caption = if waiting {
        "WAITING"
    } else if f.paused {
        "PAUSED"
    } else {
        mode
    };
    c.text(
        (x + 58.0, y - 12.0),
        top,
        9.0,
        if f.notice == Notice::Battery {
            CORAL
        } else {
            DIM
        },
    );
    c.text((x + 58.0, y + 11.0), caption, 14.0, WHITE);
}

pub fn render(f: &Frame, size: Size) -> Result<Pixmap> {
    let Size(w, h) = size;
    let Size(base_w, base_h) = f.size();
    let scale = (w as f32 / base_w as f32).min(h as f32 / base_h as f32);
    let mut image = Pixmap::new(w, h).ok_or("invalid overlay dimensions")?;
    let mut c = Canvas {
        pixmap: &mut image,
        transform: Transform::from_scale(scale, scale),
    };
    if f.wheel_alpha > 0.0 {
        wheel(&mut c, f);
        slider(&mut c, f);
        actions(&mut c, f);
        battery(&mut c, f);
    }
    if f.hud_enabled && f.toast_alpha > 0.0 {
        toast(
            &mut c,
            f,
            if f.wheel_alpha > 0.0 {
                (CENTER.0, 52.0)
            } else {
                (168.0, 52.0)
            },
        );
    }
    // The two groups have disjoint bounds. Fade each composited group once
    // rather than fading its many overlapping paths independently.
    let split = ((100.0 * scale) as usize).min(h as usize) * w as usize * 4;
    let (top, bottom) = image.data_mut().split_at_mut(split);
    for (bytes, opacity) in [(top, f.toast_alpha), (bottom, f.wheel_alpha)] {
        if opacity < 1.0 {
            let a = (opacity * 255.0).round() as u16;
            for ch in bytes {
                *ch = ((u16::from(*ch) * a + 127) / 255) as u8;
            }
        }
    }
    Ok(image)
}
