//! A blocking IPC reader publishes only visually relevant changes. Repeated
//! daemon telemetry never queues frames or wakes an idle display loop.
#[cfg(test)]
mod tests;
use crate::{
    Result,
    renderer::{Frame, MODES, Notice},
};
use dualfusion_ipc::{
    IpcEnvelope, IpcEvent, IpcRequest, IpcResponse, MAX_LINE_BYTES, OutputMode, RadialSector,
    ScreenAnchor, SliderTarget, Topic, decode_line, encode_line,
};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::net::{UnixDatagram, UnixStream},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq)]
pub struct Scene {
    pub frame: Frame,
    pub hud_anchor: ScreenAnchor,
    pub radial_anchor: ScreenAnchor,
    pub toast: Option<Instant>,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            frame: Frame::default(),
            hud_anchor: ScreenAnchor::BottomCenter,
            radial_anchor: ScreenAnchor::Center,
            toast: None,
        }
    }
}

// The v1 Ok envelope validates JSON but discards extension data. Select
// immediate members only (ignoring quoted separators and nested objects);
// decode their values with the same IPC codec as the rest of the stream.
fn member<'a>(object: &'a str, key: &str) -> Option<&'a str> {
    let body = object.trim().strip_prefix('{')?.strip_suffix('}')?;
    let (mut quoted, mut escaped, mut depth) = (false, false, 0);
    for field in body.split(|c| {
        if escaped {
            escaped = false;
        } else if quoted && c == '\\' {
            escaped = true;
        } else if c == '"' {
            quoted = !quoted;
        } else if !quoted {
            match c {
                '{' | '[' => depth += 1,
                '}' | ']' => depth -= 1,
                ',' if depth == 0 => return true,
                _ => {}
            }
        }
        false
    }) {
        let (name, value) = field.split_once(':')?;
        if name.trim() == key {
            return Some(value.trim());
        }
    }
    None
}

#[derive(Default)]
struct Model {
    scene: Scene,
    profile: Option<String>,
    got_state: bool,
    low: bool,
}
impl Model {
    fn settings(&mut self, reply: &[u8]) -> Result<()> {
        let data = member(std::str::from_utf8(reply)?, "\"data\"").ok_or("missing settings")?;
        let field = |name| member(data, name).ok_or("missing overlay setting");
        let enabled = decode_line::<bool>(field("\"hud_enabled\"")?)?;
        let hud = decode_line::<ScreenAnchor>(field("\"hud_anchor\"")?)?;
        let radial = decode_line::<ScreenAnchor>(field("\"radial_anchor\"")?)?;
        self.scene.frame.hud_enabled = enabled;
        if !enabled {
            self.scene.toast = None;
        }
        self.scene.hud_anchor = hud;
        // While open the live wheel snapshot is authoritative.
        if self.scene.frame.wheel_alpha == 0.0 {
            self.scene.radial_anchor = radial;
        }
        Ok(())
    }

    fn event(&mut self, event: IpcEvent, now: Instant) {
        let f = &mut self.scene.frame;
        match event {
            IpcEvent::State(s) => {
                let low = s
                    .battery
                    .is_some_and(|b| b.percent <= 15 && !b.charging && !b.full);
                let reason = if !f.hud_enabled {
                    None
                } else if low && !self.low {
                    Some(Notice::Battery)
                } else if self.got_state && self.profile != s.active_profile_id {
                    Some(Notice::Profile)
                } else if f.model != s.model || f.paused != s.paused || f.mode != s.effective_mode {
                    Some(Notice::Mode)
                } else {
                    None
                };
                if let Some(notice) = reason {
                    f.notice = notice;
                    self.scene.toast = Some(now);
                }
                self.low = low;
                self.got_state = true;
                self.profile = s.active_profile_id;
                f.model = s.model;
                f.mode = s.effective_mode;
                f.paused = s.paused;
                f.hidden_pad = s.hide_physical;
                f.battery = s.battery.map(|b| b.percent);
                f.charging = s.battery.is_some_and(|b| b.charging);
            }
            IpcEvent::Radial(r) => {
                f.wheel_alpha = if r.open { 1.0 } else { 0.0 };
                if !r.open {
                    return;
                }
                self.scene.radial_anchor = r.anchor;
                f.selected = match r.highlighted_sector {
                    RadialSector::None => None,
                    RadialSector::Direct => Some(OutputMode::Direct),
                    RadialSector::Ds4 => Some(OutputMode::Ds4),
                    RadialSector::Xbox360 => Some(OutputMode::Xbox360),
                    RadialSector::VirtualDs5 => Some(OutputMode::VirtualDs5),
                    RadialSector::Keyboard => Some(OutputMode::Keyboard),
                };
                f.pop = MODES.map(|m| if Some(m) == f.selected { 1.0 } else { 0.0 });
                f.angle = r.right_stick_angle_deg;
                f.magnitude = r.right_stick_magnitude.clamp(0.0, 1.0);
                f.target = r.slider_target;
                f.slider = (r.slider_value
                    / if r.slider_target == SliderTarget::A2hGain {
                        4.0
                    } else {
                        100.0
                    })
                .clamp(0.0, 1.0);
                if let Some(b) = r.battery {
                    f.battery = Some(b.percent);
                    f.charging = b.charging;
                }
            }
            _ => {}
        }
    }
}

pub struct Client {
    pub wake: UnixDatagram,
    scene: Arc<Mutex<Scene>>,
}
impl Client {
    pub fn latest(&self) -> Scene {
        let mut byte = [0];
        while self.wake.recv(&mut byte).is_ok() {}
        *self.scene.lock().unwrap()
    }
}

fn session(path: &Path, mut publish: impl FnMut(Scene), backoff: &mut Duration) -> Result<()> {
    let mut socket = UnixStream::connect(path)?;
    let request = IpcEnvelope::new(
        1,
        IpcRequest::Subscribe {
            topics: vec![Topic::State, Topic::Radial],
            telemetry_hz: 60,
        },
    );
    const SETTINGS: &[u8] = b"{\"id\":2,\"op\":\"get_app_settings\"}\n";
    const REFRESH: Duration = Duration::from_secs(1);
    socket.write_all(SETTINGS)?;
    socket.write_all(&encode_line(&request)?)?;
    let mut refresh = Instant::now() + REFRESH;
    let mut input = BufReader::new(socket);
    let mut model = Model::default();
    let mut buf = Vec::new();
    let mut last_closed = Vec::new();
    loop {
        // Check before deduplicating heartbeats, even on an idle connection.
        if Instant::now() >= refresh {
            input.get_mut().write_all(SETTINGS)?;
            refresh = Instant::now() + REFRESH;
        }
        if input.buffer().is_empty() {
            let mut fds = [PollFd::new(input.get_ref(), PollFlags::IN)];
            let timeout = Timespec::try_from(refresh.saturating_duration_since(Instant::now()))?;
            match poll(&mut fds, Some(&timeout)) {
                Ok(0) | Err(rustix::io::Errno::INTR) => continue,
                Err(e) => return Err(e.into()),
                Ok(_) => {}
            }
        }
        buf.clear();
        input
            .by_ref()
            .take(MAX_LINE_BYTES as u64)
            .read_until(b'\n', &mut buf)?;
        if buf.last() != Some(&b'\n') {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
        }
        // Closed-wheel heartbeats dominate idle traffic. Skip only byte-for-byte
        // duplicates, never suppress a reopen after a different radial event.
        if buf == last_closed {
            continue;
        }
        let event = match decode_line::<IpcEvent>(&buf) {
            Ok(event) => event,
            Err(e) => match decode_line::<IpcResponse>(&buf) {
                Ok(IpcResponse::Ok { id: 1 } | IpcResponse::Error { id: 2, .. }) => continue,
                Ok(IpcResponse::Ok { id: 2 }) => {
                    let old = model.scene;
                    model.settings(&buf)?;
                    if old != model.scene {
                        publish(model.scene);
                    }
                    continue;
                }
                _ => return Err(e.into()),
            },
        };
        *backoff = Duration::from_millis(100);
        if let IpcEvent::Radial(r) = &event {
            last_closed.clear();
            if !r.open {
                last_closed.extend_from_slice(&buf);
            }
        }
        let old = model.scene;
        model.event(event, Instant::now());
        if old != model.scene {
            publish(model.scene);
        }
    }
}

pub fn connect(path: PathBuf) -> Result<Client> {
    let (tx, wake) = UnixDatagram::pair()?;
    wake.set_nonblocking(true)?;
    tx.set_nonblocking(true)?;
    let scene = Arc::new(Mutex::new(Scene::default()));
    let output = scene.clone();
    thread::Builder::new()
        .name("overlay-ipc".into())
        .spawn(move || {
            let publish = |next: Scene| {
                let mut last = output.lock().unwrap();
                if *last != next {
                    *last = next;
                    // A full datagram queue means a wakeup is already pending.
                    let _ = tx.send(&[1]);
                }
            };
            let mut wait = Duration::from_millis(100);
            while Arc::strong_count(&output) > 1 {
                let _ = session(&path, publish, &mut wait);
                publish(Scene::default());
                thread::sleep(wait);
                wait = (wait * 2).min(Duration::from_secs(5));
            }
        })?;
    Ok(Client { wake, scene })
}
