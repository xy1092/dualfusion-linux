mod gamescope_x11;
#[cfg(test)]
mod tests;
mod wayland_layer;

use crate::{
    Result,
    ipc_client::{Client, Scene},
    renderer::{self, Frame, Size},
};
use dualfusion_ipc::ScreenAnchor;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use std::{
    env,
    os::{fd::AsFd, unix::net::UnixDatagram},
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Auto,
    Gamescope,
    Wayland,
}

fn choose(set: impl Fn(&str) -> bool, has_atom: impl FnOnce() -> bool) -> Kind {
    let x11 = set("DISPLAY");
    let wayland = set("WAYLAND_DISPLAY") || set("WAYLAND_SOCKET");
    let gamescope =
        set("GAMESCOPE_WAYLAND_DISPLAY") || set("STEAM_GAMEPADUI") || (x11 && has_atom());
    if x11 && (gamescope || !wayland) {
        Kind::Gamescope
    } else {
        Kind::Wayland
    }
}

const INSET: u32 = 18;
/// Common anchor axes: -1 leading edge, 0 centered, 1 trailing edge.
fn axes(anchor: ScreenAnchor) -> (i8, i8) {
    use ScreenAnchor::*;
    match anchor {
        TopLeft => (-1, -1),
        TopCenter => (0, -1),
        TopRight => (1, -1),
        Center => (0, 0),
        BottomLeft => (-1, 1),
        BottomCenter => (0, 1),
        BottomRight => (1, 1),
    }
}
fn position(screen: Size, size: Size, anchor: ScreenAnchor) -> (i32, i32) {
    let axis = |edge, space: u32| {
        let margin = INSET.min(space / 2);
        (match edge {
            -1 => margin,
            1 => space - margin,
            _ => space / 2,
        }) as i32
    };
    let (x, y) = axes(anchor);
    (
        axis(x, screen.0.saturating_sub(size.0)),
        axis(y, screen.1.saturating_sub(size.1)),
    )
}

/// tiny-skia stores premultiplied RGBA. Both protocols use a packed ARGB
/// integer; the byte order of the X server need not match that of the host.
fn pixels(f: &Frame, size: Size, little: bool) -> Result<Vec<u8>> {
    let mut bytes = renderer::render(f, size)?.take();
    for p in bytes.as_chunks_mut::<4>().0 {
        let [r, g, b, a] = *p;
        *p = if little { [b, g, r, a] } else { [a, r, g, b] };
    }
    Ok(bytes)
}

fn wait_fd(display: &impl AsFd, wake: &UnixDatagram, timeout: Option<Duration>) -> Result<bool> {
    let mut fds = [
        PollFd::new(display, PollFlags::IN),
        PollFd::new(wake, PollFlags::IN),
    ];
    let ts = timeout.map(Timespec::try_from).transpose()?;
    match poll(&mut fds, ts.as_ref()) {
        Err(rustix::io::Errno::INTR) => Ok(false),
        Err(e) => Err(e.into()),
        Ok(_) => Ok(!fds[0].revents().is_empty()),
    }
}
trait Display {
    /// Wait for a display event, a new IPC scene or the next animation frame.
    /// True requests a repaint even if the rendered content did not change.
    fn wait(&mut self, wake: &UnixDatagram, timeout: Option<Duration>) -> Result<bool>;
    fn show(&mut self, frame: &Frame, anchor: ScreenAnchor) -> Result<()>;
    fn hide(&mut self) -> Result<()>;
}

fn approach(old: f32, target: f32, dt: f32) -> f32 {
    let next = target + (old - target) * (-dt * 22.0).exp();
    if (next - target).abs() < 0.002 {
        target
    } else {
        next
    }
}
fn animate(old: &Frame, scene: Scene, dt: f32, now: Instant) -> (Frame, bool) {
    let mut f = scene.frame;
    let target = f.wheel_alpha;
    f.wheel_alpha = approach(old.wheel_alpha, target, dt);
    let mut moving = target != f.wheel_alpha;
    if f.wheel_alpha > 0.0 {
        f.slider = approach(old.slider, scene.frame.slider, dt);
        for (v, prev) in f.pop.iter_mut().zip(old.pop) {
            *v = approach(prev, *v, dt);
        }
        moving |= f.slider != scene.frame.slider || f.pop != scene.frame.pop;
    }
    if let Some(start) = scene.toast.filter(|_| f.hud_enabled) {
        let age = now.saturating_duration_since(start).as_secs_f32();
        if age < 2.6 {
            f.toast_alpha = (age / 0.14).min((2.6 - age) / 0.32).clamp(0.0, 1.0);
            f.iris = 1.0 - age / 2.6;
            moving = true;
        }
    }
    (f, moving)
}

pub fn run(kind: Kind, client: Client) -> Result<()> {
    let mut kind = kind;
    if kind == Kind::Auto {
        let set = |key: &str| {
            env::var_os(key)
                .is_some_and(|s| !s.is_empty() && (key != "STEAM_GAMEPADUI" || s != "0"))
        };
        let x11 = set("DISPLAY");
        kind = choose(set, gamescope_x11::has_atom);
        if kind == Kind::Wayland {
            match wayland_layer::Layer::connect() {
                Ok(layer) => return drive(layer, client),
                Err(e) if x11 => eprintln!("layer-shell unavailable ({e}), falling back to X11"),
                Err(e) => return Err(e),
            }
        } else {
            match gamescope_x11::Window::connect() {
                Ok(window) => return drive(window, client),
                Err(e) => eprintln!("X11 unavailable ({e}), trying layer-shell"),
            }
        }
        kind = if kind == Kind::Wayland {
            Kind::Gamescope
        } else {
            Kind::Wayland
        };
    }
    match kind {
        Kind::Gamescope => drive(gamescope_x11::Window::connect()?, client),
        Kind::Wayland => drive(wayland_layer::Layer::connect()?, client),
        Kind::Auto => unreachable!(),
    }
}

// Use the animated geometry: a closing wheel keeps its position until
// the compositor switches to the smaller, standalone toast surface.
fn frame_anchor(frame: &Frame, scene: &Scene) -> ScreenAnchor {
    if frame.wheel_alpha > 0.0 {
        scene.radial_anchor
    } else {
        scene.hud_anchor
    }
}

fn drive(mut display: impl Display, client: Client) -> Result<()> {
    let mut last = Instant::now();
    let mut frame = Scene::default().frame;
    let mut anchor = ScreenAnchor::Center;
    let mut dirty = false;
    let mut earliest = last;
    loop {
        let mut scene = client.latest();
        // IPC and compositor wakeups can arrive between animation ticks.
        // Coalesce them without turning every wakeup into an extra upload.
        while let Some(delay) = earliest.checked_duration_since(Instant::now()) {
            dirty |= display.wait(&client.wake, Some(delay))?;
            scene = client.latest();
        }
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.05);
        last = now;
        let (next, moving) = animate(&frame, scene, dt, now);
        let next_anchor = frame_anchor(&next, &scene);
        if next.visible() {
            if dirty || frame != next || anchor != next_anchor {
                display.show(&next, next_anchor)?;
                earliest = now + Duration::from_secs_f64(1.0 / 120.0);
            }
        } else if frame.visible() {
            display.hide()?;
        }
        frame = next;
        anchor = next_anchor;
        let timeout =
            moving.then(|| Duration::from_secs_f64(1.0 / 90.0).saturating_sub(now.elapsed()));
        dirty = display.wait(&client.wake, timeout)?;
    }
}
