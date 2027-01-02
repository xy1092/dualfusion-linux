//! Small single-stroke lettering and shape primitives in logical coordinates.
//! Commands use pairs of decimal digits (x,y); spaces lift the pen.
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder,
    Pixmap, Point, Shader, SpreadMode, Stroke, Transform,
};

pub type Pos = (f32, f32);
pub type Rgb = u32;

pub fn polar((x, y): Pos, r: f32, degrees: f32) -> Pos {
    let (s, c) = degrees.to_radians().sin_cos();
    (x + c * r, y + s * r)
}
pub fn color(rgb: Rgb, alpha: u8) -> Color {
    Color::from_rgba8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, alpha)
}
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 8, 16]
        .into_iter()
        .map(|shift| {
            let channel = |n: Rgb| ((n >> shift) & 255u32) as f32;
            ((channel(a) * (1.0 - t) + channel(b) * t).round() as u32) << shift
        })
        .sum()
}
pub fn rounded((x, y): Pos, w: f32, h: f32, r: f32) -> Path {
    let mut p = PathBuilder::new();
    let r = r.min(w * 0.5).min(h * 0.5);
    let q = 0.448 * r;
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.cubic_to(x + w - q, y, x + w, y + q, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.cubic_to(x + w, y + h - q, x + w - q, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.cubic_to(x + q, y + h, x, y + h - q, x, y + h - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + q, x + q, y, x + r, y);
    p.close();
    p.finish().unwrap()
}

pub fn circle((x, y): Pos, r: f32) -> Path {
    PathBuilder::from_circle(x, y, r).unwrap()
}

pub fn line(points: &[Pos]) -> Path {
    let mut p = PathBuilder::new();
    p.move_to(points[0].0, points[0].1);
    for &(x, y) in &points[1..] {
        p.line_to(x, y);
    }
    p.finish().unwrap()
}

pub fn arc(p: &mut PathBuilder, center: Pos, r: f32, start: f32, end: f32, new: bool) {
    let n = ((end - start).abs() / 60.0).ceil().max(1.0) as usize;
    let step = (end - start) / n as f32;
    let k = 4.0 / 3.0 * (step.to_radians() / 4.0).tan() * r;
    let (x, y) = polar(center, r, start);
    if new {
        p.move_to(x, y);
    } else {
        p.line_to(x, y);
    }
    for i in 0..n {
        let a = start + step * i as f32;
        let b = a + step;
        let (x1, y1) = polar(polar(center, r, a), k, a + 90.0);
        let (x, y) = polar(center, r, b);
        let (x2, y2) = polar((x, y), k, b - 90.0);
        p.cubic_to(x1, y1, x2, y2, x, y);
    }
}

pub struct Canvas<'a> {
    pub pixmap: &'a mut Pixmap,
    pub transform: Transform,
}
impl Canvas<'_> {
    pub fn fill(&mut self, path: &Path, rgb: Rgb, alpha: u8) {
        let mut paint = Paint::default();
        paint.set_color(color(rgb, alpha));
        self.pixmap
            .fill_path(path, &paint, FillRule::Winding, self.transform, None);
    }
    pub fn gradient(&mut self, path: &Path, from: Pos, to: Pos, a: Rgb, b: Rgb) {
        let shader = LinearGradient::new(
            Point::from_xy(from.0, from.1),
            Point::from_xy(to.0, to.1),
            vec![
                GradientStop::new(0.0, color(a, 255)),
                GradientStop::new(1.0, color(b, 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap_or(Shader::SolidColor(color(a, 255)));
        let paint = Paint {
            shader,
            ..Default::default()
        };
        self.pixmap
            .fill_path(path, &paint, FillRule::Winding, self.transform, None);
    }
    pub fn stroke(&mut self, path: &Path, width: f32, rgb: Rgb, alpha: u8) {
        let mut paint = Paint::default();
        paint.set_color(color(rgb, alpha));
        let style = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        self.pixmap
            .stroke_path(path, &paint, &style, self.transform, None);
    }
    pub fn segment(&mut self, points: &[Pos], width: f32, rgb: Rgb) {
        self.stroke(&line(points), width, rgb, 255);
    }
    pub fn sweep(&mut self, center: Pos, r: f32, angles: Pos, width: f32, rgb: Rgb) {
        if (angles.0 - angles.1).abs() < 0.05 {
            return;
        }
        let mut p = PathBuilder::new();
        arc(&mut p, center, r, angles.0, angles.1, true);
        self.stroke(&p.finish().unwrap(), width, rgb, 255);
    }
    pub fn panel(&mut self, at: Pos, w: f32, h: f32, r: f32) {
        let (x, y) = at;
        let path = rounded(at, w, h, r);
        self.stroke(&path, 9.0, 0x020713, 40);
        self.fill(&path, 0x0b1221, 244);
        self.stroke(&path, 1.5, 0x829abb, 112);
        self.stroke(
            &rounded((x + 3.0, y + 3.0), w - 6.0, h - 6.0, r - 3.0),
            1.0,
            0x40516b,
            64,
        );
    }
    pub fn text(&mut self, center: Pos, label: &str, height: f32, rgb: Rgb) {
        let scale = height / 8.0;
        let mut x = center.0 - (label.len() as f32 * 9.0 - 3.0) * scale * 0.5;
        let y = center.1 - height * 0.5;
        let mut path = PathBuilder::new();
        for b in label.bytes() {
            for stroke in glyph(b).split_whitespace() {
                for (i, pair) in stroke.as_bytes().as_chunks::<2>().0.iter().enumerate() {
                    let px = x + f32::from(pair[0] - b'0') * scale;
                    let py = y + f32::from(pair[1] - b'0') * scale;
                    if i == 0 {
                        path.move_to(px, py);
                    } else {
                        path.line_to(px, py);
                    }
                }
            }
            x += scale * 9.0;
        }
        if let Some(path) = path.finish() {
            self.stroke(&path, (scale * 1.25).max(1.35), rgb, 255);
        }
    }
}

fn glyph(key: u8) -> &'static str {
    match key {
        b'A' => "08204068 1555",
        b'B' => "08005061635404 5465675808",
        b'C' => "6050100107185867",
        b'D' => "08004062664808",
        b'E' => "60000868 0454",
        b'F' => "080060 0454",
        b'G' => "60501001071858676444",
        b'H' => "0008 6068 0464",
        b'I' => "1050 3038 1858",
        b'J' => "206067581807",
        b'K' => "0008 0560 2468",
        b'L' => "000868",
        b'M' => "0800356068",
        b'N' => "08006860",
        b'O' | b'0' => "105061675818070110",
        b'P' => "08005061635404",
        b'Q' => "105061675818070110 4568",
        b'R' => "08005061635404 3468",
        b'S' => "615010010314546567581807",
        b'T' => "0060 3038",
        b'U' => "000718586760",
        b'V' => "003860",
        b'W' => "0007356760",
        b'X' => "0068 6008",
        b'Y' => "003460 3438",
        b'Z' => "00600868",
        b'1' => "123038 1858",
        b'2' => "011050616354150868",
        b'3' => "005061635434 5465675808",
        b'4' => "5058 400565",
        b'5' => "600004546567581807",
        b'6' => "6050200207185867655404",
        b'7' => "006028",
        b'8' => "105061635414030110 1405071858676554",
        b'9' => "0858676150100103145463",
        b'%' => "6008 0010110100 5767685857",
        b'.' => "3738",
        b'-' => "1454",
        _ => "",
    }
}
