//! Single physical device and its active virtual endpoints. All discovery,
//! creation, grabs and ACL changes happen at connection/mode boundaries.
use crate::audio::{Audio, BT, Route, USB};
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
            if last.0[1] & 4 != 0 && out.0[1] & 12 == 0 {
                out.release_lightbar();
            }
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct EndpointTarget {
    pub mode: OutputMode,
    pub edge_persona: bool,
    pub xbox_impulse_triggers: bool,
    pub hide: bool,
    pub pointer: bool,
}

impl EndpointTarget {
    fn same_pad(self, other: Self) -> bool {
        self.mode == other.mode
            && match self.mode {
                OutputMode::VirtualDs5 => self.edge_persona == other.edge_persona,
                OutputMode::Xbox360 => self.xbox_impulse_triggers == other.xbox_impulse_triggers,
                _ => true,
            }
    }
}

#[derive(Default)]
struct EndpointConfig {
    attempted: Option<EndpointTarget>,
    retry_at: Option<u64>,
}
impl EndpointConfig {
    fn due(&self, config: EndpointTarget, now: u64) -> bool {
        self.attempted != Some(config) || self.retry_at.is_some_and(|t| now >= t)
    }
    fn finish(&mut self, config: EndpointTarget, now: u64, diag: &mut Diagnostics) {
        self.attempted = Some(config);
        self.retry_at = (diag.virtual_failed || diag.auxiliary_failed).then_some(now + 1_000_000);
        diag.effective_mode = Some(if diag.virtual_failed {
            OutputMode::Direct
        } else {
            config.mode
        });
    }
}

pub struct Devices {
    pub physical: Device,
    audio: Arc<Audio>,
    usb_route: Option<Route>,
    classic_xbox: Option<Uinput>,
    hid: Option<Uhid>,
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
        let mut devices = Self {
            physical,
            audio: audio.clone(),
            usb_route: None,
            classic_xbox: None,
            hid: None,
            keyboard: None,
            isolation: None,
            config: EndpointConfig::default(),
            output: OutputArbiter::default(),
            no_acl,
        };
        devices.sync_usb_route(diag);
        devices
    }

    // A separate DSP report never commits or unlatches feedback state.
    fn sync_usb_route(&mut self, diag: &mut Diagnostics) {
        if self.physical.id.transport != Transport::Usb {
            return;
        }
        // USB has its own microphone; it does not depend on the BT Opus stream.
        let mut route = Route::capture(&self.audio, true);
        if self.audio.usb_speaker_test.load(Acquire) {
            route.volume = route.volume.max(25);
        }
        if self.usb_route != Some(route) {
            if self.physical.write(&route.state()).is_ok() {
                self.usb_route = Some(route);
            } else {
                diag.write_errors += 1;
            }
        }
    }

    pub fn retry_failed(&mut self) {
        if self.config.retry_at.is_some() {
            self.config.retry_at = Some(0);
        }
    }

    pub fn configure(&mut self, config: EndpointTarget, now: u64, diag: &mut Diagnostics) {
        let EndpointTarget {
            mode,
            edge_persona,
            xbox_impulse_triggers,
            hide,
            pointer,
        } = config;
        if !self.config.due(config, now) {
            if let Some(guard) = &mut self.isolation {
                diag.isolation_degraded = guard.check(now);
            }
            return;
        }
        if self.config.attempted.is_none_or(|c| !c.same_pad(config)) {
            self.release_feedback();
            self.classic_xbox = None;
            self.hid = None;
            self.keyboard = None;
            self.output = OutputArbiter::default();
        }
        let primary = match mode {
            OutputMode::Xbox360 if self.classic_xbox.is_none() && self.hid.is_none() => {
                if xbox_impulse_triggers {
                    match Uhid::xbox() {
                        Ok(pad) => self.hid = Some(pad),
                        Err(e) => eprintln!("Xbox Series UHID unavailable, trying Xbox 360: {e}"),
                    }
                }
                if self.hid.is_none() {
                    Uinput::create(true).map(|pad| self.classic_xbox = Some(pad))
                } else {
                    Ok(())
                }
            }
            OutputMode::Ds4 | OutputMode::VirtualDs5 if self.hid.is_none() => {
                Uhid::create(&self.physical, mode == OutputMode::Ds4, edge_persona)
                    .map(|pad| self.hid = Some(pad))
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
        if self.hid.is_some()
            || self.classic_xbox.is_some()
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
    pub fn feedback(&mut self, paused: bool, now_us: u64, strength: u8, diag: &mut Diagnostics) {
        if paused {
            self.output.game = OutputState47::default();
        }
        for _ in 0..16 {
            let result = if let Some(pad) = &mut self.hid {
                pad.next(now_us)
            } else if let Some(pad) = &mut self.classic_xbox {
                pad.feedback(now_us / 1000, paused)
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
        if let Some(pad) = &mut self.hid
            && pad.is_xbox()
        {
            // A timed snapshot replaces (never merges) expired trigger ownership.
            self.output.game = pad.xbox_state(now_us, strength, paused);
        }
    }

    pub fn reconcile(&mut self, mut local: LocalOutput, diag: &mut Diagnostics) {
        self.sync_usb_route(diag);
        // uinput fallback has no native trigger channel.
        if self.classic_xbox.is_some() {
            local.manual_triggers = true;
        }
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
            .classic_xbox
            .as_mut()
            .map_or(Ok(()), |pad| pad.gamepad(Default::default()));
        let hid = self.hid.as_mut().map_or(Ok(()), |pad| {
            if pad.is_xbox() {
                pad.send_xbox(Default::default())
            } else {
                pad.send(frame)
            }
        });
        let keys = self.keyboard.as_mut().map_or(Ok(()), Uinput::release_keys);
        xbox.and(hid).and(keys)
    }

    pub fn deliver(&mut self, mapped: &MappedOutput, diag: &mut Diagnostics) {
        let result = match (mapped.gamepad, &mut self.classic_xbox, &mut self.hid) {
            (Some(GamepadOutput::Xbox360(x)), Some(pad), _) => pad.gamepad(x),
            (Some(GamepadOutput::Xbox360(x)), _, Some(pad)) => pad.send_xbox(x),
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
    fn usb_dsp_updates_are_independent_of_held_feedback() {
        use std::os::{fd::OwnedFd, unix::net::UnixDatagram};
        let (tx, rx) = UnixDatagram::pair().unwrap();
        rx.set_nonblocking(true).unwrap();
        let receive = || {
            let mut packet = [0; 48];
            assert_eq!(rx.recv(&mut packet).unwrap(), packet.len());
            packet
        };
        let audio = Arc::<Audio>::default();
        audio.volume.store(0, Release);
        let mut diag = Diagnostics::default();
        let physical = Device::simulated_usb(OwnedFd::from(tx).into());
        let mut dev = Devices::attach(physical, true, &mut diag, &audio);
        let mut dsp = [0; 48];
        dsp[..11].copy_from_slice(&[2, 0xf0, 0xc3, 0, 0, 0, 0, 64, 0x39, 0, 0]);
        dsp[38..40].copy_from_slice(&[2, 2]);
        assert_eq!(receive(), dsp);

        let mut local = LocalOutput::default();
        local
            .test
            .rumble(40, 50)
            .left_trigger(proto::AdaptiveTriggerEffect::Raw([7; 11]))
            .lightbar([1, 2, 3]);
        dev.reconcile(local, &mut diag);
        assert_eq!(receive()[3..5], [40, 50]);
        let held = dev.output.last_state;
        audio.usb_speaker_test.store(true, Release);
        dev.reconcile(local, &mut diag);
        dsp[6] = 70;
        assert_eq!(receive(), dsp);
        audio.usb_speaker_test.store(false, Release);
        dev.reconcile(local, &mut diag);
        dsp[6] = 0;
        assert_eq!(receive(), dsp);
        audio.volume.store(100, Release);
        dev.reconcile(local, &mut diag);
        dsp[6] = 100;
        assert_eq!(receive(), dsp);
        audio.headset.store(true, Release);
        dev.reconcile(local, &mut diag);
        dsp[5..9].copy_from_slice(&[127, 0, 64, 8]);
        assert_eq!(receive(), dsp);
        audio.muted.store(true, Release);
        dev.reconcile(local, &mut diag);
        dsp[7..11].copy_from_slice(&[0, 8, 1, 16]);
        assert_eq!(receive(), dsp);
        dev.reconcile(local, &mut diag);
        assert_eq!(
            rx.recv(&mut dsp).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        assert_eq!(dev.output.last_state, held);
        assert!(dev.output.rumble_latched);
        assert_eq!(diag.write_errors, 0);
    }

    #[test]
    fn xbox_uhid_reports_rescale_and_release_through_arbiter() {
        use std::os::{fd::OwnedFd, unix::net::UnixDatagram};

        let (user, kernel) = UnixDatagram::pair().unwrap();
        user.set_nonblocking(true).unwrap();
        kernel.set_nonblocking(true).unwrap();
        let mut diag = Diagnostics::default();
        let physical = Device::simulated_usb(std::fs::File::create("/dev/null").unwrap());
        let mut dev = Devices::attach(physical, true, &mut diag, &Arc::default());
        dev.hid = Some(Uhid::xbox_on(OwnedFd::from(user).into()).unwrap());
        let mut buf = [0; 4380];
        assert_eq!(kernel.recv(&mut buf).unwrap(), 280 + 283);
        dev.neutral(&RawFrame::default()).unwrap();
        assert_eq!(kernel.recv(&mut buf).unwrap(), 6 + 17);
        assert_eq!(&buf[4..6], &17u16.to_ne_bytes());
        assert_eq!(buf[6], 1);

        // UHID_OUTPUT and UHID_SET_REPORT both update the same four clocks.
        let mut event = [0; 4103];
        event[..4].copy_from_slice(&6u32.to_ne_bytes());
        event[4..13].copy_from_slice(&[3, 15, 100, 50, 20, 40, 2, 0, 0]);
        event[4100..4102].copy_from_slice(&9u16.to_ne_bytes());
        kernel.send(&event).unwrap();
        dev.feedback(false, 0, 100, &mut diag);
        let mut local = LocalOutput {
            percent: 50,
            ..Default::default()
        };
        local.state.left_trigger(Off).right_trigger(Off);
        let first = dev.output.resolve(local, false, false);
        assert_eq!(first.0[2..4], [51, 25]);
        assert_eq!(first.0[21..24], [0x26, 255, 3]);
        assert_eq!(first.0[24..27], [255; 3]);
        dev.output.commit(first);

        event[..4].copy_from_slice(&13u32.to_ne_bytes());
        event[4..8].copy_from_slice(&42u32.to_ne_bytes());
        event[8] = 3;
        event[10..12].copy_from_slice(&9u16.to_ne_bytes());
        event[12..21].copy_from_slice(&[3, 3, 0, 0, 100, 0, 3, 0, 0]);
        kernel.send(&event[..21]).unwrap();
        dev.feedback(false, 100, 50, &mut diag);
        assert_eq!(kernel.recv(&mut buf).unwrap(), 10);
        assert_eq!(&buf[..4], &14u32.to_ne_bytes());
        assert_eq!(&buf[4..8], &42u32.to_ne_bytes());
        assert_eq!(&buf[8..10], &[0, 0]);
        let scaled = dev.output.resolve(local, false, false);
        assert_eq!(scaled.0[2..4], [0, 127]);
        assert_eq!((scaled.0[30], scaled.0[19]), (28, 22));
        assert_eq!(scaled.0[24] & 7, 3);
        local.manual_triggers = true;
        assert_eq!(dev.output.resolve(local, false, false).0[21], 5);
        local.manual_triggers = false;

        event[..4].copy_from_slice(&9u32.to_ne_bytes());
        event[8] = 5;
        kernel.send(&event[..10]).unwrap();
        dev.feedback(false, 200, 4, &mut diag);
        assert_eq!(kernel.recv(&mut buf).unwrap(), 12);
        assert_eq!(&buf[..4], &10u32.to_ne_bytes());
        assert_eq!(&buf[8..10], &(libc::EIO as u16).to_ne_bytes());
        let left = dev.output.resolve(local, false, false);
        assert_eq!(left.0[0] & 12, 8);
        assert_eq!(dev.output.transition(left).0[10], 5);
        dev.output.commit(left);
        dev.feedback(false, 20_000, 100, &mut diag);
        let expired = dev.output.resolve(local, false, false);
        assert_eq!(expired.0[0] & 12, 0);
        assert_eq!(dev.output.transition(expired).0[21], 5);
        assert_eq!(expired.0[3], 127);
        dev.feedback(true, 20_001, 100, &mut diag);
        dev.feedback(false, 20_002, 100, &mut diag);
        assert_eq!(dev.output.game.0[2..4], [0, 0]);
        assert_eq!(diag.write_errors, 0);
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
        let targets = EndpointTarget {
            mode: OutputMode::Xbox360,
            edge_persona: false,
            xbox_impulse_triggers: true,
            hide: true,
            pointer: true,
        };
        c.finish(targets, 0, &mut d);
        assert_eq!(d.effective_mode, Some(OutputMode::Direct));
        assert!(!c.due(targets, 10));
        assert!(c.due(targets, 1_000_000));
        assert!(c.due(
            EndpointTarget {
                hide: false,
                ..targets
            },
            10
        ));
        let classic = EndpointTarget {
            xbox_impulse_triggers: false,
            ..targets
        };
        assert!(c.due(classic, 10));
        assert!(!targets.same_pad(classic));
        d.virtual_failed = false;
        d.auxiliary_failed = true;
        c.finish(targets, 1_000_000, &mut d);
        assert_eq!(d.effective_mode, Some(targets.mode));
        assert!(c.due(targets, 2_000_000));
        d.auxiliary_failed = false;
        c.finish(targets, 2_000_000, &mut d);
        assert!(!c.due(targets, 5_000_000));
    }
}
