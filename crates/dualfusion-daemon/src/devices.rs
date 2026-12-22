//! Single physical device and its active virtual endpoints. All discovery,
//! creation, grabs and ACL changes happen at connection/mode boundaries.
use crate::audio::{Audio, BT, USB};
use crate::linux::{
    hidhide::{Isolation, has_external_holders},
    hidraw::{self, Device},
    uhid_out::Uhid,
    uinput_out::Uinput,
};
use dualfusion_core::{GamepadOutput, MappedOutput, OutputMode, RawFrame, Transport};
use dualfusion_proto::{self as proto, AdaptiveTriggerEffect::Off, OutputState47};
use std::sync::{Arc, atomic::Ordering::*};
use std::{io, os::fd::AsRawFd};

#[derive(Default, Clone, Copy)]
pub struct Diagnostics {
    pub usb: crate::overclock::UsbInfo,
    pub packets: [u64; 4],
    pub write_errors: u64,
    pub isolation_degraded: bool,
    pub virtual_failed: bool,
    pub auxiliary_failed: bool,
    pub effective_mode: Option<OutputMode>,
    pub open_failed: bool,
    pub haptic_peak: u8,
    pub audio_peak: u8,
}

impl Diagnostics {
    pub fn endpoint_status(&self) -> (Option<OutputMode>, bool, bool, bool) {
        (
            self.effective_mode,
            self.virtual_failed,
            self.auxiliary_failed,
            self.isolation_degraded,
        )
    }
}

#[derive(Default)]
struct OutputArbiter {
    game: OutputState47,
    last_state: Option<OutputState47>,
    rumble_latched: bool,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct LocalOutput {
    pub state: OutputState47,
    pub test: OutputState47,
    pub manual_triggers: bool,
    pub paused: bool,
    pub percent: u8,
}

impl OutputArbiter {
    // Keep the unscaled, unmasked game fields. Ending a test or moving the
    // slider must work even if the game never sends another FF update.
    fn resolve(&self, local: LocalOutput, voice: bool, bt: bool) -> OutputState47 {
        let mut out = if local.paused {
            OutputState47::default()
        } else {
            self.game
        };
        out.scale_rumble(local.percent);
        let mut own = local.state;
        if !local.manual_triggers {
            own.0[0] &= !12;
        }
        // Off means return RGB ownership to the game, not write black.
        if own.0[1] & 8 != 0 && out.0[1] & 12 != 0 {
            own.0[1] &= !8;
        }
        out.merge(own);
        if !local.paused {
            out.merge(local.test);
        }
        if self.rumble_latched && !out.has_rumble() {
            out.rumble(0, 0);
        }
        if out.0[1] & 2 != 0 {
            out.0[9] = (out.0[9] & !0x10) | (own.0[8] << 4);
        }
        if voice && bt {
            out.0[0] &= !0xf0;
        }
        if voice && out.has_rumble() {
            out.0[2..4].fill(0);
        }
        // BT must retain a valid stop through mailbox coalescing; the
        // single pacer writer converts it to a PCM restore at send time.
        if !bt && out.has_rumble() && out.0[2..4] == [0, 0] {
            out.restore_pcm();
        }
        out
    }

    fn transition(&self, mut out: OutputState47) -> OutputState47 {
        if let Some(last) = self.last_state {
            // Release each previously owned side independently. A game may
            // only have authored one trigger when a two-sided test ends.
            if last.0[0] & !out.0[0] & 4 != 0 && last.0[10] != 5 {
                out.right_trigger(Off);
            }
            if last.0[0] & !out.0[0] & 8 != 0 && last.0[21] != 5 {
                out.left_trigger(Off);
            }
        }
        out
    }

    fn commit(&mut self, state: OutputState47) {
        self.rumble_latched = state.has_rumble() && state.0[2..4] != [0, 0];
        self.last_state = Some(state);
    }
}

#[derive(Default)]
struct EndpointConfig {
    attempted: Option<(OutputMode, bool, bool, bool)>,
    retry_at: Option<u64>,
}
impl EndpointConfig {
    fn due(&self, config: (OutputMode, bool, bool, bool), now: u64) -> bool {
        self.attempted != Some(config) || self.retry_at.is_some_and(|t| now >= t)
    }
    fn finish(&mut self, config: (OutputMode, bool, bool, bool), now: u64, diag: &mut Diagnostics) {
        self.attempted = Some(config);
        self.retry_at = (diag.virtual_failed || diag.auxiliary_failed).then_some(now + 1_000_000);
        diag.effective_mode = Some(if diag.virtual_failed {
            OutputMode::Direct
        } else {
            config.0
        });
    }
}

pub struct Devices {
    pub physical: Device,
    audio: Arc<Audio>,
    xbox: Option<Uinput>,
    sony: Option<Uhid>,
    keyboard: Option<Uinput>,
    isolation: Option<Isolation>,
    config: EndpointConfig,
    output: OutputArbiter,
    no_acl: bool,
}

impl Devices {
    pub fn discover(no_acl: bool, diag: &mut Diagnostics, audio: &Arc<Audio>) -> Option<Self> {
        let paths = hidraw::candidates().ok()?;
        diag.open_failed = false;
        for path in paths {
            match Device::connect(&path, audio) {
                Ok(physical) => {
                    return Some(Self::attach(physical, no_acl, diag, audio));
                }
                Err(_) => diag.open_failed = true,
            }
        }
        None
    }

    pub fn attach(
        physical: Device,
        no_acl: bool,
        diag: &mut Diagnostics,
        audio: &Arc<Audio>,
    ) -> Self {
        diag.open_failed = false;
        if physical.id.transport == Transport::Usb {
            diag.usb = crate::overclock::UsbInfo::inspect(&physical.parent);
            audio.connect(USB);
        } else {
            audio.connect(BT);
        }
        Self {
            physical,
            audio: audio.clone(),
            xbox: None,
            sony: None,
            keyboard: None,
            isolation: None,
            config: EndpointConfig::default(),
            output: OutputArbiter::default(),
            no_acl,
        }
    }

    pub fn retry_failed(&mut self) {
        if self.config.retry_at.is_some() {
            self.config.retry_at = Some(0);
        }
    }

    pub fn configure(
        &mut self,
        mode: OutputMode,
        edge_persona: bool,
        hide: bool,
        pointer: bool,
        now: u64,
        diag: &mut Diagnostics,
    ) {
        let config = (mode, edge_persona, hide, pointer);
        if !self.config.due(config, now) {
            if let Some(guard) = &mut self.isolation {
                diag.isolation_degraded = guard.check(now);
            }
            return;
        }
        if self
            .config
            .attempted
            .is_none_or(|c| c.0 != mode || (mode == OutputMode::VirtualDs5 && c.1 != edge_persona))
        {
            self.release_feedback();
            self.xbox = None;
            self.sony = None;
            self.keyboard = None;
            self.output = OutputArbiter::default();
        }
        let primary = match mode {
            OutputMode::Xbox360 if self.xbox.is_none() => {
                Uinput::create(true).map(|pad| self.xbox = Some(pad))
            }
            OutputMode::Ds4 | OutputMode::VirtualDs5 if self.sony.is_none() => {
                Uhid::create(&self.physical, mode == OutputMode::Ds4, edge_persona)
                    .map(|pad| self.sony = Some(pad))
            }
            OutputMode::Keyboard if self.keyboard.is_none() => {
                Uinput::create(false).map(|kbd| self.keyboard = Some(kbd))
            }
            _ => Ok(()),
        };
        diag.virtual_failed = primary.is_err();
        if let Err(e) = primary {
            eprintln!("virtual output unavailable: {e}");
        }
        diag.auxiliary_failed = false;
        if mode != OutputMode::Keyboard {
            if !pointer || diag.virtual_failed {
                self.keyboard = None;
            } else if self.keyboard.is_none() {
                match Uinput::create(false) {
                    Ok(kbd) => self.keyboard = Some(kbd),
                    Err(e) => {
                        diag.auxiliary_failed = true;
                        eprintln!("auxiliary keyboard/mouse unavailable: {e}");
                    }
                }
            }
        }
        self.config.finish(config, now, diag);
        if mode == OutputMode::Direct || !hide || diag.virtual_failed {
            self.isolation = None;
        } else if self.isolation.is_none() {
            let held = !self.no_acl && has_external_holders(&self.physical.file);
            self.isolation = Some(Isolation::acquire(
                &mut self.physical,
                &self.audio,
                self.no_acl,
                held,
            ));
        }
        diag.isolation_degraded = self.isolation.as_mut().is_some_and(|g| g.check(now));
    }

    fn release_feedback(&mut self) {
        if self.sony.is_some()
            || self.xbox.is_some()
            || self.output.rumble_latched
            || self
                .output
                .last_state
                .is_some_and(|state| state.0[0] & 12 != 0 || state.0[1] & 4 != 0)
        {
            let mut reset = OutputState47::default();
            reset
                .rumble(0, 0)
                .left_trigger(proto::AdaptiveTriggerEffect::Off)
                .right_trigger(proto::AdaptiveTriggerEffect::Off)
                .release_lightbar();
            if self.physical.id.transport == Transport::Usb {
                if self.output.rumble_latched {
                    let _ = self.physical.write(&reset);
                }
                reset.restore_pcm();
            }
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
        }
        if fds[0].revents & libc::POLLIN == 0 {
            return Ok(None);
        }
        self.physical.read()
    }
    pub fn feedback(&mut self, paused: bool, now_ms: u64, diag: &mut Diagnostics) {
        if paused {
            self.output.game = OutputState47::default();
        }
        for _ in 0..16 {
            let result = if let Some(pad) = &mut self.sony {
                pad.next()
            } else if let Some(pad) = &mut self.xbox {
                pad.feedback(now_ms, paused)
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
            if self.output.game == OutputState47::default() {
                self.output.game = body;
            } else {
                self.output.game.merge(body);
            }
        }
    }

    pub fn reconcile(&mut self, local: LocalOutput, diag: &mut Diagnostics) {
        let next = self.output.resolve(
            local,
            self.audio.voice_active.load(Acquire),
            self.physical.id.transport == Transport::Bluetooth,
        );
        if Some(next) != self.output.last_state {
            // Explicitly stop the previously selected motor family before
            // returning control to USB PCM, even on a slider-only transition.
            if self.physical.id.transport == Transport::Usb
                && self.output.rumble_latched
                && !next.has_rumble()
            {
                let last = self.output.last_state.unwrap();
                let mut stop = OutputState47::default();
                stop.0[0] = last.0[0] & 3;
                stop.0[38] = last.0[38] & 4;
                if self.physical.write(&stop).is_err() {
                    diag.write_errors += 1;
                    return;
                }
            }
            if self.physical.write(&self.output.transition(next)).is_ok() {
                self.output.commit(next);
            } else {
                diag.write_errors += 1;
            }
        }
    }

    pub fn neutral(&mut self, frame: &RawFrame) -> io::Result<()> {
        // Attempt every endpoint even if another one is temporarily full.
        let xbox = self
            .xbox
            .as_mut()
            .map_or(Ok(()), |pad| pad.gamepad(Default::default()));
        let sony = self.sony.as_mut().map_or(Ok(()), |pad| pad.send(frame));
        let keys = self.keyboard.as_mut().map_or(Ok(()), Uinput::release_keys);
        xbox.and(sony).and(keys)
    }

    pub fn deliver(&mut self, mapped: &MappedOutput, diag: &mut Diagnostics) {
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
    }
}

impl Drop for Devices {
    fn drop(&mut self) {
        self.audio.connect(0);
        self.release_feedback();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_local_and_test_have_independent_trigger_and_rgb_ownership() {
        let mut a = OutputArbiter::default();
        let mut local = LocalOutput::default();
        local
            .state
            .left_trigger(Off)
            .right_trigger(Off)
            .release_lightbar();
        a.game
            .left_trigger(proto::AdaptiveTriggerEffect::Raw([7; 11]))
            .lightbar([1, 2, 3]);
        for bt in [false, true] {
            local.state.mic_led(proto::MicLed::Solid);
            let native = a.resolve(local, false, bt);
            assert_eq!(native.0[0] & 12, 8);
            assert_eq!(native.0[21..32], [7; 11]);
            assert_eq!(native.0[44..], [1, 2, 3]);
            a.commit(native);
            local.manual_triggers = true;
            local.state.lightbar([4, 5, 6]);
            let manual = a.resolve(local, false, bt);
            assert_eq!(manual.0[21], 5);
            assert_eq!(manual.0[44..], [4, 5, 6]);
            a.commit(manual);
            local
                .test
                .left_trigger(proto::AdaptiveTriggerEffect::Raw([9; 11]));
            assert_eq!(a.resolve(local, false, bt).0[21], 9);
            local.test = OutputState47::default();
            local.manual_triggers = false;
            local.state.release_lightbar();
            assert_eq!(a.resolve(local, false, bt).0[21], 7);
            a.last_state = None;
        }
    }

    #[test]
    fn held_game_rumble_rescales_without_feedback_and_restores_pcm() {
        for enhanced in [false, true] {
            let mut a = OutputArbiter::default();
            a.game.rumble(200, 120);
            if enhanced {
                a.game.0[0] = 0;
                a.game.0[38] = 4;
            }
            let mut local = LocalOutput {
                percent: 50,
                ..Default::default()
            };
            let info = allocation_counter::measure(|| {
                let first = a.resolve(local, false, false);
                assert_eq!(first.0[2..4], [100, 60]);
                a.commit(first);
                assert!(a.rumble_latched);
                assert!(!a.resolve(local, true, false).has_rumble());
                local.percent = 0;
                let stop = a.resolve(local, false, false);
                assert_eq!(
                    (stop.0[0], stop.0[1], stop.0[36], stop.0[38]),
                    (0, 64, 0, 0)
                );
                a.commit(stop);
                assert!(!a.rumble_latched);
                local.percent = 100;
                assert_eq!(a.resolve(local, false, false).0[2..4], [200, 120]);
            });
            assert_eq!(info.count_total, 0);
        }
    }

    #[test]
    fn primary_failure_retries_same_mode_and_aux_failure_preserves_primary() {
        let mut c = EndpointConfig::default();
        let mut d = Diagnostics {
            virtual_failed: true,
            ..Default::default()
        };
        let targets = (OutputMode::Xbox360, false, true, true);
        c.finish(targets, 0, &mut d);
        assert_eq!(d.effective_mode, Some(OutputMode::Direct));
        assert!(!c.due(targets, 10));
        assert!(c.due(targets, 1_000_000));
        assert!(c.due((targets.0, false, false, true), 10));
        d.virtual_failed = false;
        d.auxiliary_failed = true;
        c.finish(targets, 1_000_000, &mut d);
        assert_eq!(d.effective_mode, Some(targets.0));
        assert!(c.due(targets, 2_000_000));
        d.auxiliary_failed = false;
        c.finish(targets, 2_000_000, &mut d);
        assert!(!c.due(targets, 5_000_000));
    }
}
