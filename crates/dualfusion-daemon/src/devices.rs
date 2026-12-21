//! Single physical device and its active virtual endpoints. All discovery,
//! creation, grabs and ACL changes happen at connection/mode boundaries.
use crate::audio::{Audio, BT, USB};
use crate::linux::{
    hidhide::{Isolation, NoopAclController, SetfaclController},
    hidraw::{self, Device},
    uhid_out::Uhid,
    uinput_out::Uinput,
};
use dualfusion_core::{GamepadOutput, MappedOutput, OutputMode, RawFrame, Transport};
use dualfusion_proto::{self as proto, OutputState47, UsbOverrides};
use std::sync::{Arc, atomic::Ordering::*};
use std::{io, os::fd::AsRawFd};

#[derive(Default, Clone, Copy)]
pub struct Diagnostics {
    pub usb: crate::overclock::UsbInfo,
    pub packets: [u64; 4],
    pub write_errors: u64,
    pub isolation_degraded: bool,
    pub virtual_failed: bool,
    pub open_failed: bool,
    pub haptic_peak: u8,
    pub audio_peak: u8,
}

pub struct Devices {
    pub physical: Device,
    audio: Arc<Audio>,
    xbox: Option<Uinput>,
    sony: Option<Uhid>,
    keyboard: Option<Uinput>,
    isolation: Option<Isolation>,
    configured: Option<(OutputMode, bool, bool)>,
    last_state: Option<OutputState47>,
    no_acl: bool,
}

impl Devices {
    pub fn discover(no_acl: bool, diag: &mut Diagnostics, audio: &Arc<Audio>) -> Option<Self> {
        let paths = hidraw::candidates().ok()?;
        diag.open_failed = false;
        for path in paths {
            match Device::connect(&path, audio) {
                Ok(physical) => {
                    diag.open_failed = false;
                    if physical.id.transport == Transport::Usb {
                        diag.usb = crate::overclock::UsbInfo::inspect(&physical.parent);
                    }
                    audio.connect(if physical.id.transport == Transport::Usb {
                        USB
                    } else {
                        BT
                    });
                    return Some(Self {
                        physical,
                        audio: audio.clone(),
                        xbox: None,
                        sony: None,
                        keyboard: None,
                        isolation: None,
                        configured: None,
                        last_state: None,
                        no_acl,
                    });
                }
                Err(_) => diag.open_failed = true,
            }
        }
        None
    }

    pub fn configure(
        &mut self,
        mode: OutputMode,
        hide: bool,
        pointer: bool,
        diag: &mut Diagnostics,
    ) {
        let config = (mode, hide, pointer);
        if self.configured == Some(config) {
            return;
        }
        let old = self.configured.replace(config);
        let changed = old.is_none_or(|c| c.0 != mode);
        if changed {
            self.release_feedback();
            self.isolation = None;
            self.xbox = None;
            self.sony = None;
            self.keyboard = None;
            self.last_state = None;
        }
        let result = (|| -> io::Result<()> {
            if changed {
                match mode {
                    OutputMode::Xbox360 => self.xbox = Some(Uinput::create(true)?),
                    OutputMode::Ds4 | OutputMode::VirtualDs5 => {
                        self.sony = Some(Uhid::create(&self.physical, mode == OutputMode::Ds4)?)
                    }
                    _ => {}
                }
            }
            if mode == OutputMode::Keyboard || (mode != OutputMode::Direct && pointer) {
                if self.keyboard.is_none() {
                    self.keyboard = Some(Uinput::create(false)?);
                }
            } else {
                self.keyboard = None;
            }
            Ok(())
        })();
        if let Err(e) = result {
            eprintln!("virtual output unavailable: {e}");
            diag.virtual_failed = true;
        } else if changed {
            diag.virtual_failed = false;
        }
        if mode == OutputMode::Direct || !hide || diag.virtual_failed {
            self.isolation = None;
        } else if self.isolation.is_none() {
            let guard = Isolation::acquire(
                &self.physical,
                if self.no_acl {
                    Box::new(NoopAclController)
                } else {
                    Box::new(SetfaclController::default())
                },
            );
            self.isolation = Some(guard);
        }
        diag.isolation_degraded = self.isolation.as_ref().is_some_and(|g| g.degraded);
    }

    fn release_feedback(&mut self) {
        if self.sony.is_some()
            || self.xbox.is_some()
            || self.last_state.is_some_and(|state| state.0[0] & 15 != 0)
        {
            let mut reset = OutputState47::default();
            reset
                .rumble(0, 0)
                .left_trigger(proto::AdaptiveTriggerEffect::Off)
                .right_trigger(proto::AdaptiveTriggerEffect::Off);
            let _ = self.physical.write(&reset);
        }
    }

    pub fn read(&mut self) -> io::Result<Option<RawFrame>> {
        let mut fds =
            [self.physical.file.as_raw_fd(), self.audio.hid_wake.fd()].map(|fd| libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            });
        // SAFETY: two initialized pollfds, bounded timeout to service control
        // changes, UHID feature requests and feedback even without new input.
        let n = unsafe { libc::poll(fds.as_mut_ptr(), 2, 4) };
        if n < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::Interrupted {
                return Ok(None);
            }
            return Err(e);
        }
        if fds[0].revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0 {
            return Err(io::ErrorKind::NotConnected.into());
        }
        if fds[1].revents != 0 {
            self.audio.hid_wake.clear();
            if self.physical.id.transport == Transport::Usb {
                let mut state = OutputState47::default();
                state.mic_led(if self.audio.muted.load(Acquire) {
                    proto::MicLed::Solid
                } else {
                    proto::MicLed::Off
                });
                if self.physical.write(&state).is_err() {
                    self.audio.stats.errors.fetch_add(1, Relaxed);
                }
            }
        }
        if fds[0].revents & libc::POLLIN == 0 {
            return Ok(None);
        }
        self.physical.read()
    }
    fn write(&mut self, state: &OutputState47, diag: &mut Diagnostics) {
        if self.physical.write(state).is_err() {
            diag.write_errors += 1;
        }
    }
    pub fn feedback(&mut self, rumble: u8, paused: bool, now_ms: u64, diag: &mut Diagnostics) {
        for _ in 0..16 {
            let result = if let Some(pad) = &mut self.sony {
                pad.next()
            } else if let Some(pad) = &mut self.xbox {
                pad.feedback(now_ms)
            } else {
                break;
            };
            let body = match result {
                Ok(Some(b)) => b,
                Ok(None) => break,
                Err(_) => {
                    diag.write_errors += 1;
                    break;
                }
            };
            if paused {
                continue;
            }
            let next = match self.physical.id.transport {
                Transport::Usb => {
                    proto::prepare_usb_passthrough_body47(&body.0, rumble, UsbOverrides::default())
                }
                Transport::Bluetooth => Some(proto::prepare_bt_passthrough_body47(
                    &body.0,
                    rumble,
                    self.audio.voice_active.load(Acquire),
                    self.audio.mic_enabled(),
                )),
            };
            if let Some(mut next) = next {
                // A game may request its own LED, but the selected microphone
                // is authoritative for orange LED and DSP mute state.
                if next.0[1] & 1 != 0 {
                    next.0[8] = u8::from(self.audio.muted.load(Acquire));
                }
                if next.0[1] & 2 != 0 && self.audio.muted.load(Acquire) {
                    next.0[9] |= 0x10;
                }
                self.write(&next, diag);
            }
        }
    }
    pub fn deliver(&mut self, mapped: &MappedOutput, state: OutputState47, diag: &mut Diagnostics) {
        let result = match (mapped.gamepad, &mut self.xbox, &mut self.sony) {
            (Some(GamepadOutput::Xbox360(x)), Some(pad), _) => pad.gamepad(x),
            (Some(GamepadOutput::Ds4(x)), _, Some(pad)) => pad.send(&x.frame),
            (Some(GamepadOutput::VirtualDs5(x)), _, Some(pad)) => pad.send(&x.frame),
            _ => Ok(()),
        };
        if result.is_err() {
            diag.write_errors += 1;
        }
        if let Some(kbd) = &mut self.keyboard
            && kbd.keyboard(&mapped.keyboard).is_err()
        {
            diag.write_errors += 1;
        }
        // Do not continuously overwrite game-owned state with the profile.
        if self.last_state != Some(state) {
            let before = diag.write_errors;
            self.write(&state, diag);
            if before == diag.write_errors {
                self.last_state = Some(state);
            }
        }
    }
}

impl Drop for Devices {
    fn drop(&mut self) {
        self.audio.connect(0);
        self.release_feedback();
    }
}
