//! uinput setup and feedback (linux/uinput.h). Event buffers live on the stack.
use super::{checked, open, report};
use dualfusion_core::{KeyboardMouseDelta, Xbox360Output};
use dualfusion_proto::{MICROSOFT_VID, OutputState47, XBOX360_PID};
use std::{
    fs::File,
    io::{self, Read},
    mem::size_of,
    os::fd::AsRawFd,
};

const U: u32 = 'U' as u32;
const EV_KEY: u16 = 1;
const EV_REL: u16 = 2;
const EV_ABS: u16 = 3;
const EV_FF: u16 = 0x15;
const FF_RUMBLE: u16 = 0x50;
const FF_CAPACITY: usize = 16;
const XBOX_KEYS: [(u16, u16); 11] = [
    (0x1000, 304),
    (0x2000, 305),
    (0x4000, 307),
    (0x8000, 308),
    (0x100, 310),
    (0x200, 311),
    (0x20, 314),
    (0x10, 315),
    (0x400, 316),
    (0x40, 317),
    (0x80, 318),
];
const MOUSE_KEYS: [u16; 5] = [272, 273, 274, 275, 276];
const REL_CODES: [u16; 6] = [0, 1, 12, 11, 6, 8];

fn configure(file: &File, number: u32, value: u16) -> io::Result<()> {
    // SAFETY: UI_SET_*BIT use an integer argument for the selected event code.
    checked(unsafe {
        libc::ioctl(
            file.as_raw_fd(),
            libc::_IOW::<i32>(U, number),
            i32::from(value),
        )
    })?;
    Ok(())
}

#[derive(Default, Clone, Copy)]
struct Effect {
    motors: [u8; 2],
    duration_ms: u16,
    delay_ms: u16,
}
#[derive(Default)]
struct Pointer {
    keys: [u64; 12],
    buttons: u8,
    carry: [f32; 4],
    detents: [i32; 2],
}
impl Pointer {
    fn relative(&mut self, out: &KeyboardMouseDelta) -> [i32; 6] {
        let mut values = [0; 6];
        for (i, v) in [out.dx, out.dy, out.wheel_x, out.wheel_y]
            .into_iter()
            .enumerate()
        {
            self.carry[i] += v;
            values[i] = self.carry[i].trunc() as i32;
            self.carry[i] -= values[i] as f32;
        }
        for i in 0..2 {
            self.detents[i] = self.detents[i].saturating_add(values[i + 2]);
            values[i + 4] = self.detents[i] / 120;
            self.detents[i] %= 120;
        }
        values
    }
}

pub struct Uinput {
    file: File,
    pointer: Pointer,
    effects: [Effect; FF_CAPACITY],
    playing: Option<(usize, u64, u64)>,
    motors: [u8; 2],
}

impl Uinput {
    pub fn create(xbox: bool) -> io::Result<Self> {
        let file = open("/dev/uinput")?;
        configure(&file, 100, EV_KEY)?;
        let (name, vendor, product) = if xbox {
            configure(&file, 100, EV_ABS)?;
            configure(&file, 100, EV_FF)?;
            configure(&file, 107, FF_RUMBLE)?;
            for (_, key) in XBOX_KEYS {
                configure(&file, 101, key)?;
            }
            for code in [0, 1, 2, 3, 4, 5, 16, 17] {
                let (minimum, maximum) = match code {
                    2 | 5 => (0, 255),
                    16 | 17 => (-1, 1),
                    _ => (-32768, 32767),
                };
                configure(&file, 103, code)?;
                let abs = libc::uinput_abs_setup {
                    code,
                    absinfo: libc::input_absinfo {
                        value: 0,
                        minimum,
                        maximum,
                        fuzz: 0,
                        flat: 0,
                        resolution: 0,
                    },
                };
                // SAFETY: UI_ABS_SETUP reads this initialized UAPI struct.
                checked(unsafe {
                    libc::ioctl(
                        file.as_raw_fd(),
                        libc::_IOW::<libc::uinput_abs_setup>(U, 4),
                        &abs,
                    )
                })?;
            }
            ("Microsoft X-Box 360 pad", MICROSOFT_VID, XBOX360_PID)
        } else {
            configure(&file, 100, EV_REL)?;
            for code in REL_CODES {
                configure(&file, 102, code)?;
            }
            // Exclude BTN_JOYSTICK and BTN_GAMEPAD: otherwise udev classifies
            // this keyboard as an additional gamepad.
            for key in (1..=0x2ff)
                .filter(|k| {
                    !(0x100..0x160).contains(k) && !(0x220..0x224).contains(k) && *k < 0x2c0
                })
                .chain(MOUSE_KEYS)
            {
                configure(&file, 101, key)?;
            }
            ("DualFusion Keyboard Mouse", 0x1d6b, 0xdf01)
        };
        let mut setup = libc::uinput_setup {
            id: libc::input_id {
                bustype: 3,
                vendor,
                product,
                version: 0x0114,
            },
            name: [0; 80],
            ff_effects_max: if xbox { FF_CAPACITY as u32 } else { 0 },
        };
        for (dst, b) in setup.name.iter_mut().zip(name.bytes()) {
            *dst = b as libc::c_char;
        }
        // SAFETY: UI_DEV_SETUP copies the struct; UI_DEV_CREATE takes no data.
        checked(unsafe {
            libc::ioctl(
                file.as_raw_fd(),
                libc::_IOW::<libc::uinput_setup>(U, 3),
                &setup,
            )
        })?;
        checked(unsafe { libc::ioctl(file.as_raw_fd(), libc::_IO(U, 1)) })?;
        Ok(Self {
            file,
            pointer: Pointer::default(),
            effects: [Effect::default(); FF_CAPACITY],
            playing: None,
            motors: [0; 2],
        })
    }
    pub fn gamepad(&mut self, x: Xbox360Output) -> io::Result<()> {
        let pressed = |bit: u16| i32::from(x.buttons & bit != 0);
        for (code, v) in [
            (0, i32::from(x.lx)),
            (1, i32::from(x.ly.saturating_neg())),
            (2, x.lt.into()),
            (3, x.rx.into()),
            (4, x.ry.saturating_neg().into()),
            (5, x.rt.into()),
            (16, pressed(8) - pressed(4)),
            (17, pressed(2) - pressed(1)),
        ] {
            event(&mut self.file, EV_ABS, code, v)?;
        }
        for (bit, code) in XBOX_KEYS {
            event(&mut self.file, EV_KEY, code, pressed(bit))?;
        }
        event(&mut self.file, 0, 0, 0)
    }

    pub fn release_keys(&mut self) -> io::Result<()> {
        self.keyboard(&KeyboardMouseDelta::default())?;
        self.pointer = Pointer::default();
        Ok(())
    }

    pub fn keyboard(&mut self, out: &KeyboardMouseDelta) -> io::Result<()> {
        let mut changed = false;
        // Release old shortcuts before pressing new ones. Within a chord,
        // modifiers go down first and come up last, regardless of keycode.
        if self.pointer.keys != out.keys {
            for (down, modifier) in [(false, false), (false, true), (true, true), (true, false)] {
                for (word, (&last, &next)) in self.pointer.keys.iter().zip(&out.keys).enumerate() {
                    let mut diff = if down { next & !last } else { last & !next };
                    while diff != 0 {
                        let code = word as u16 * 64 + diff.trailing_zeros() as u16;
                        if matches!(code, 29 | 42 | 54 | 56 | 97 | 100 | 125 | 126) == modifier {
                            event(&mut self.file, EV_KEY, code, i32::from(down))?;
                        }
                        diff &= diff - 1;
                    }
                }
            }
            changed = true;
        }
        for (i, code) in MOUSE_KEYS.into_iter().enumerate() {
            if (self.pointer.buttons ^ out.mouse_buttons) & (1 << i) != 0 {
                event(
                    &mut self.file,
                    EV_KEY,
                    code,
                    i32::from(out.mouse_buttons & (1 << i) != 0),
                )?;
                changed = true;
            }
        }
        for (code, v) in REL_CODES.into_iter().zip(self.pointer.relative(out)) {
            if v != 0 {
                event(&mut self.file, EV_REL, code, v)?;
                changed = true;
            }
        }
        if changed {
            event(&mut self.file, 0, 0, 0)?;
        }
        self.pointer.keys = out.keys;
        self.pointer.buttons = out.mouse_buttons;
        Ok(())
    }

    pub fn feedback(&mut self, now_ms: u64, paused: bool) -> io::Result<Option<OutputState47>> {
        // The arbiter discards game output during pause. Still service FF
        // uploads/playback, but deduplicate only values actually forwarded.
        if paused {
            self.motors = [0; 2];
        }
        let mut buf = [0u8; size_of::<libc::input_event>()];
        for _ in 0..16 {
            match self.file.read(&mut buf) {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
                Ok(n) if n != buf.len() => return Err(io::ErrorKind::UnexpectedEof.into()),
                _ => {}
            }
            let fields = &buf[buf.len() - 8..];
            let kind = u16::from_ne_bytes([fields[0], fields[1]]);
            let code = u16::from_ne_bytes([fields[2], fields[3]]);
            let value = i32::from_ne_bytes(fields[4..].try_into().unwrap());
            match (kind, code) {
                (0x101, 1) => self.upload(value as u32)?,
                (0x101, 2) => self.erase(value as u32)?,
                (EV_FF, id) if usize::from(id) < FF_CAPACITY => {
                    self.play(usize::from(id), value, now_ms)
                }
                _ => {}
            }
        }
        if paused {
            return Ok(None);
        }
        let next = match self.playing {
            Some((id, start, end)) if (start..end).contains(&now_ms) => self.effects[id].motors,
            _ => [0; 2],
        };
        if next == self.motors {
            return Ok(None);
        }
        self.motors = next;
        let mut body = OutputState47::default();
        body.rumble(next[0], next[1]);
        Ok(Some(body))
    }

    fn play(&mut self, id: usize, repeats: i32, now: u64) {
        if repeats <= 0 {
            if self.playing.is_some_and(|p| p.0 == id) {
                self.playing = None;
            }
        } else {
            let effect = self.effects[id];
            let start = now + u64::from(effect.delay_ms);
            let end = if effect.duration_ms == 0 {
                u64::MAX
            } else {
                start + u64::from(effect.duration_ms) * repeats as u64
            };
            self.playing = Some((id, start, end));
        }
    }

    fn upload(&mut self, request_id: u32) -> io::Result<()> {
        // SAFETY: uinput_ff_upload is a POD with integer fields and union storage.
        let mut request: libc::uinput_ff_upload = unsafe { std::mem::zeroed() };
        request.request_id = request_id;
        let fd = self.file.as_raw_fd();
        // SAFETY: the paired UI_BEGIN/END_FF_UPLOAD ioctls borrow the same request.
        checked(unsafe {
            libc::ioctl(
                fd,
                libc::_IOWR::<libc::uinput_ff_upload>(U, 200),
                &mut request,
            )
        })?;
        let effect = &request.effect;
        if effect.type_ == FF_RUMBLE
            && let Some(slot) = self.effects.get_mut(effect.id as usize)
        {
            let raw = effect.u[0].to_ne_bytes();
            let strong = u16::from_ne_bytes([raw[0], raw[1]]);
            let weak = u16::from_ne_bytes([raw[2], raw[3]]);
            *slot = Effect {
                motors: [(weak >> 8) as u8, (strong >> 8) as u8],
                duration_ms: effect.replay.length,
                delay_ms: effect.replay.delay,
            };
            request.retval = 0;
        } else {
            request.retval = -libc::EINVAL;
        }
        checked(unsafe {
            libc::ioctl(fd, libc::_IOW::<libc::uinput_ff_upload>(U, 201), &request)
        })?;
        Ok(())
    }
    fn erase(&mut self, request_id: u32) -> io::Result<()> {
        let mut request = libc::uinput_ff_erase {
            request_id,
            retval: 0,
            effect_id: 0,
        };
        let fd = self.file.as_raw_fd();
        // SAFETY: both erase ioctls use this initialized request.
        checked(unsafe {
            libc::ioctl(
                fd,
                libc::_IOWR::<libc::uinput_ff_erase>(U, 202),
                &mut request,
            )
        })?;
        let id = request.effect_id as usize;
        if let Some(slot) = self.effects.get_mut(id) {
            *slot = Effect::default();
            self.play(id, 0, 0);
        } else {
            request.retval = -libc::EINVAL;
        }
        checked(unsafe { libc::ioctl(fd, libc::_IOW::<libc::uinput_ff_erase>(U, 203), &request) })?;
        Ok(())
    }
}

fn event(file: &mut File, kind: u16, code: u16, value: i32) -> io::Result<()> {
    let mut buf = [0; size_of::<libc::input_event>()];
    let offset = buf.len() - 8;
    buf[offset..offset + 2].copy_from_slice(&kind.to_ne_bytes());
    buf[offset + 2..offset + 4].copy_from_slice(&code.to_ne_bytes());
    buf[offset + 4..].copy_from_slice(&value.to_ne_bytes());
    report(file, &buf)
}
impl Drop for Uinput {
    fn drop(&mut self) {
        // SAFETY: UI_DEV_DESTROY takes no argument.
        unsafe {
            libc::ioctl(self.file.as_raw_fd(), libc::_IO(U, 2));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_resyncs_only_still_playing_force_feedback() {
        use std::os::{fd::OwnedFd, unix::net::UnixDatagram};
        let file = UnixDatagram::unbound().unwrap();
        file.set_nonblocking(true).unwrap();
        let mut pad = Uinput {
            file: OwnedFd::from(file).into(),
            pointer: Pointer::default(),
            effects: [Effect::default(); FF_CAPACITY],
            playing: None,
            motors: [0; 2],
        };
        pad.effects[0] = Effect {
            motors: [90, 180],
            duration_ms: 100,
            delay_ms: 0,
        };
        pad.play(0, 1, 0);
        let initial = pad.feedback(1, false).unwrap().unwrap();
        assert_eq!(initial.0[2..4], [90, 180]);
        assert!(pad.feedback(2, false).unwrap().is_none());
        assert!(pad.feedback(3, true).unwrap().is_none());
        assert_eq!(pad.feedback(4, false).unwrap(), Some(initial));
        assert!(pad.feedback(5, false).unwrap().is_none());
        assert!(pad.feedback(6, true).unwrap().is_none());
        assert!(pad.feedback(101, false).unwrap().is_none());
    }
    #[test]
    fn shortcuts_bracket_main_key_with_modifiers() {
        use std::os::{fd::OwnedFd, unix::net::UnixDatagram};
        let (tx, rx) = UnixDatagram::pair().unwrap();
        rx.set_nonblocking(true).unwrap();
        let mut pad = Uinput {
            file: OwnedFd::from(tx).into(),
            pointer: Pointer::default(),
            effects: [Effect::default(); FF_CAPACITY],
            playing: None,
            motors: [0; 2],
        };
        let mut keys = KeyboardMouseDelta::default();
        keys.action(dualfusion_core::mapping::KeyAction::Key {
            key: 30,
            modifiers: 2,
        });
        let info = allocation_counter::measure(|| {
            pad.keyboard(&keys).unwrap();
            pad.release_keys().unwrap();
        });
        assert_eq!(info.count_total, 0);
        let mut buf = [0; size_of::<libc::input_event>()];
        for (code, value) in [(42u16, 1i32), (30, 1), (0, 0), (30, 0), (42, 0), (0, 0)] {
            let n = rx.recv(&mut buf).unwrap();
            assert_eq!(buf[n - 6..n - 4], code.to_ne_bytes());
            assert_eq!(buf[n - 4..], value.to_ne_bytes());
        }
    }

    #[test]
    fn stale_release_emits_key_mouse_and_sync_once() {
        use std::os::{fd::OwnedFd, unix::net::UnixDatagram};
        let (tx, rx) = UnixDatagram::pair().unwrap();
        rx.set_nonblocking(true).unwrap();
        let mut pad = Uinput {
            file: OwnedFd::from(tx).into(),
            pointer: Pointer::default(),
            effects: [Effect::default(); FF_CAPACITY],
            playing: None,
            motors: [0; 2],
        };
        pad.pointer.keys[0] = 1 << 30;
        pad.pointer.buttons = 1;
        let info = allocation_counter::measure(|| {
            pad.release_keys().unwrap();
            pad.release_keys().unwrap();
        });
        assert_eq!(info.count_total, 0);
        let mut buf = [0; size_of::<libc::input_event>()];
        for (kind, code) in [(EV_KEY, 30), (EV_KEY, MOUSE_KEYS[0]), (0, 0)] {
            let n = rx.recv(&mut buf).unwrap();
            assert_eq!(buf[n - 8..n - 6], kind.to_ne_bytes());
            assert_eq!(buf[n - 6..n - 4], code.to_ne_bytes());
            assert_eq!(buf[n - 4..], [0; 4]);
        }
        assert_eq!(
            rx.recv(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
    }
    #[test]
    fn fractional_motion_and_signed_wheel_detents() {
        let mut p = Pointer::default();
        let delta = KeyboardMouseDelta {
            dx: 0.5,
            dy: -0.5,
            wheel_x: 60.0,
            wheel_y: -60.0,
            ..Default::default()
        };
        assert_eq!(p.relative(&delta), [0, 0, 60, -60, 0, 0]);
        assert_eq!(p.relative(&delta), [1, -1, 60, -60, 1, -1]);
    }
}
