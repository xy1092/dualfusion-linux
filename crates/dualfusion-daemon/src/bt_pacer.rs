//! Single owner of every physical Bluetooth output and of its rolling sequence.
//! See AkiR1n/DualFusion BluetoothPacer.cs (MIT), especially BuildReport33WithState.
use crate::{
    audio::{Audio, AudioTest, trim_backlog},
    opus_codec::{Decoder, Encoder},
};
use crossbeam_queue::ArrayQueue;
use dualfusion_ipc::TestKind;
use dualfusion_proto::{
    self as proto, AdaptiveTriggerEffect as Effect, OutputState47, bt_audio::*,
};
use std::{
    fs::File,
    io::{self, Read, Write},
    os::fd::{AsRawFd, FromRawFd},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::*},
    },
    thread,
    time::Instant,
};

const TICK_NS: i64 = 10_666_667;
const HOLD_TICKS: u8 = 32;

// Transparent below -3 dBFS. Compress only the peaks, preserving sign.
fn soft_limit(sample: i16) -> i16 {
    let x = f32::from(sample);
    const KNEE: f32 = 23170.0;
    const ROOM: f32 = 32767.0 - KNEE;
    if x.abs() <= KNEE {
        sample
    } else {
        (KNEE + ROOM * ((x.abs() - KNEE) / ROOM).tanh())
            .copysign(x)
            .round() as i16
    }
}

struct Mailbox {
    state: ArrayQueue<OutputState47>,
    mic: ArrayQueue<[u8; 71]>,
    stop: AtomicBool,
}
impl Default for Mailbox {
    fn default() -> Self {
        Self {
            state: ArrayQueue::new(1),
            mic: ArrayQueue::new(32),
            stop: AtomicBool::new(false),
        }
    }
}
impl Mailbox {
    fn submit(&self, new: OutputState47) {
        // Sole producer. If the consumer took the previous value between
        // operations, the new state alone belongs in the next packet.
        let next = if let Some(mut prev) = self.state.pop() {
            prev.merge(new);
            prev
        } else {
            new
        };
        let _ = self.state.push(next);
    }
}

#[derive(Default)]
pub struct Tone {
    phase: f32,
    remaining: usize,
    kind: Option<TestKind>,
    until: Option<Instant>,
    pub session: u64,
}
impl Tone {
    // One monotonic clock read per block, never per sample. Both sample
    // count and elapsed time bound playback after stalls or late delivery.
    pub fn begin_block(&mut self, audio: &Audio, now: Instant) -> bool {
        let session = audio.session.load(Acquire);
        if session != self.session {
            *self = Self {
                session,
                ..Self::default()
            };
            return true;
        }
        if let Some(until) = self.until {
            self.remaining = self.remaining.min(Self::frames_left(until, now));
            if self.remaining == 0 {
                self.until = None;
            }
        }
        false
    }
    fn frames_left(until: Instant, now: Instant) -> usize {
        (until.saturating_duration_since(now).as_micros() * 48 / 1000) as usize
    }
    pub fn start(&mut self, test: AudioTest, now: Instant) {
        self.phase = 0.0;
        self.remaining = Self::frames_left(test.until, now);
        self.kind = test.kind;
        self.until = Some(test.until);
    }
    pub fn sample(&mut self) -> Option<[i16; 4]> {
        if self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        let freq = if self.kind.is_none() { 440.0 } else { 190.0 };
        let wave = (self.phase.sin() * 24000.0) as i16;
        self.phase = (self.phase + std::f32::consts::TAU * freq / 48000.0) % std::f32::consts::TAU;
        Some(match self.kind {
            None => [wave, wave, 0, 0],
            Some(TestKind::HapticsLeft) => [0, 0, wave, 0],
            Some(TestKind::HapticsRight) => [0, 0, 0, wave],
            Some(TestKind::HapticsBoth) => [0, 0, wave, wave],
            Some(TestKind::Triggers) => [0; 4],
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Route {
    volume: u8,
    headset: bool,
    duplex: bool,
    muted: bool,
}
impl Route {
    fn state(self) -> OutputState47 {
        let mut state = OutputState47::default();
        let b = &mut state.0;
        b[0] = 0xf0;
        b[1] = 0xc3;
        let v = u16::from(self.volume.min(100));
        if self.headset {
            b[4] = (127 * v / 100) as u8;
            b[7] = 8;
        } else {
            if v != 0 {
                b[5] = (61 + 39 * v / 100) as u8;
            }
            b[7] = 0x39;
        }
        b[6] = if self.duplex && !self.muted { 64 } else { 0 };
        b[8] = u8::from(self.muted);
        b[9] = b[8] << 4;
        b[37] = 2;
        b[38] = 2;
        state
    }
}

struct BtPacer {
    seq: u8,
    codecs: Option<(Encoder<2>, Decoder<1>)>,
    rumble_latched: bool,
    audio_tail: u8,
    left: BiquadLpf,
    right: BiquadLpf,
    pending: Option<OutputState47>,
    route: Option<Route>,
    tone: Tone,
    pulse_until: Option<Instant>,
    restore: OutputState47,
    tail: u8,
}
fn peak<const C: usize>(pcm: &[[i16; C]]) -> u8 {
    (pcm.iter()
        .flatten()
        .map(|v| u32::from(v.unsigned_abs()))
        .max()
        .unwrap_or(0)
        * 100
        / 32768) as u8
}
impl BtPacer {
    fn new() -> Self {
        Self::with_codecs(Encoder::new().and_then(|enc| Decoder::new().map(|dec| (enc, dec))))
    }
    fn with_codecs(result: Result<(Encoder<2>, Decoder<1>), i32>) -> Self {
        if let Err(e) = result {
            eprintln!("libopus init failed ({e}); keeping Bluetooth HID and rear haptics");
        }
        Self {
            seq: 0,
            codecs: result.ok(),
            rumble_latched: false,
            audio_tail: 0,
            left: BiquadLpf::default(),
            right: BiquadLpf::default(),
            pending: None,
            route: None,
            tone: Tone::default(),
            pulse_until: None,
            restore: OutputState47::default(),
            tail: 0,
        }
    }
    fn enqueue(&mut self, state: OutputState47) {
        if let Some(old) = &mut self.pending {
            old.merge(state);
        } else {
            self.pending = Some(state);
        }
    }
    fn take_state(&mut self, mail: &Mailbox) {
        if let Some(state) = mail.state.pop() {
            self.restore.merge(state);
            self.enqueue(state);
        }
    }
    fn send(&mut self, w: &mut impl Write, audio: &Audio, packet: &[u8]) {
        if matches!(w.write(packet),Ok(n) if n==packet.len()) {
            self.seq = self.seq.wrapping_add(1);
            if let Some(state) = self.pending {
                if state.has_rumble() {
                    self.rumble_latched = state.0[2..4] != [0, 0];
                } else if state.0[1] & 0x40 != 0 && state.0[36] == 0 {
                    self.rumble_latched = false;
                }
            }
            self.pending = None;
            let i = match packet[0] {
                0x31 => 0,
                0x36 => 2,
                _ => 1,
            };
            audio.stats.packets[i].fetch_add(1, Relaxed);
        } else {
            audio.stats.errors.fetch_add(1, Relaxed);
        }
    }
    fn flush(&mut self, w: &mut impl Write, audio: &Audio) {
        if let Some(state) = self.pending {
            let mut bytes = [0; 78];
            proto::write_bt_output_31(self.seq, &state, &mut bytes);
            self.send(w, audio, &bytes);
        }
    }
    fn microphone(&mut self, mail: &Mailbox, audio: &Audio, active: bool) {
        let mut level = audio.stats.peaks[2].load(Relaxed);
        if !active {
            // Do not replay samples captured before a mute or source disconnect.
            for _ in 0..audio.microphone.len() {
                audio.microphone.pop();
            }
        }
        for _ in 0..mail.mic.capacity() {
            let Some(bytes) = mail.mic.pop() else { break };
            if !active {
                continue;
            }
            let mut pcm = [[0]; 480];
            if let Some((_, decoder)) = &mut self.codecs
                && decoder.decode(&bytes, &mut pcm).is_ok()
            {
                audio.stats.packets[3].fetch_add(1, Relaxed);
                level = peak(&pcm);
                for [v] in pcm {
                    audio.microphone.force_push(v);
                }
            }
        }
        audio.stats.peaks[2].store(if active { level } else { 0 }, Relaxed);
    }
    fn tick(&mut self, w: &mut impl Write, mail: &Mailbox, audio: &Audio) {
        self.take_state(mail);
        let paused = audio.paused.load(Acquire);
        let mut route = Route {
            volume: audio.volume.load(Relaxed),
            headset: audio.headset.load(Relaxed),
            duplex: self.codecs.is_some() && audio.mic_enabled(),
            muted: audio.muted.load(Acquire),
        };
        self.microphone(mail, audio, route.duplex);
        let now = Instant::now();
        if self.tone.begin_block(audio, now) {
            self.tail = 0;
            self.audio_tail = 0;
            self.left = BiquadLpf::default();
            self.right = BiquadLpf::default();
            self.route = None;
            if self.pulse_until.is_some() {
                self.pulse_until = Some(now);
            }
        }
        if let Some(test) = audio.next_test(self.tone.session, now) {
            if test.kind == Some(TestKind::Triggers) {
                self.pulse_until = Some(test.until);
            } else {
                self.tone.start(test, now);
            }
        }
        if paused {
            self.tone.remaining = 0;
        }
        if self.tone.remaining > 0 && self.tone.kind.is_none() {
            route.volume = route.volume.max(25);
        }
        if let Some(until) = self.pulse_until {
            let mut state = OutputState47::default();
            let effect = if !paused && now < until {
                Effect::MultiFeedback { strengths: [8; 10] }
            } else {
                Effect::Off
            };
            state.left_trigger(effect).right_trigger(effect);
            if paused || now >= until {
                self.pulse_until = None;
                for (mask, offset) in [(4, 10), (8, 21)] {
                    if self.restore.0[0] & mask != 0 {
                        state.0[offset..offset + 11]
                            .copy_from_slice(&self.restore.0[offset..offset + 11]);
                    }
                }
            }
            self.enqueue(state);
        }
        trim_backlog(&audio.playback);
        trim_backlog(&audio.tap);
        let mut speaker = [[0; 2]; 512];
        let mut haptics = [[0; 2]; 512];
        let gain = i32::from(audio.rumble.load(Relaxed).min(100));
        let tapping = audio.tapping.load(Acquire);
        let mut got = false;
        for (sp, hap) in speaker.iter_mut().zip(&mut haptics) {
            let frame = audio.playback.pop();
            let tap = audio.tap.pop().unwrap_or_default();
            if paused {
                continue;
            }
            let test = self.tone.sample();
            let [l, r, hl, hr] = test.or(frame).unwrap_or_default();
            got |= l != 0 || r != 0;
            *sp = [l, r].map(|v| (i32::from(v) * i32::from(route.volume) / 100) as i16);
            let extra = if tapping && test.is_none() {
                tap
            } else {
                [0; 2]
            };
            *hap = [hl.saturating_add(extra[0]), hr.saturating_add(extra[1])]
                .map(|v| (i32::from(v) * gain / 100) as i16);
        }
        audio.stats.peaks[0].store(peak(&haptics), Relaxed);
        audio.stats.peaks[1].store(peak(&speaker), Relaxed);
        let mut hap = [0; 64];
        decimate_512_to_32_haptics(&haptics, &mut self.left, &mut self.right, &mut hap);
        let can_play = self.codecs.is_some() && route.volume > 0 && !paused;
        let want_audio = can_play && (got || self.audio_tail != 0);
        self.audio_tail = if !can_play {
            0
        } else if got {
            HOLD_TICKS
        } else {
            self.audio_tail.saturating_sub(1)
        };
        let signal = want_audio
            || hap.iter().any(|&v| v != 0)
            || route.duplex
            || (got && route.volume == 0 && self.codecs.is_some());
        // The silent tail still owns the coils, including ticks with state.
        let active = signal || self.tail != 0;
        self.tail = if signal {
            HOLD_TICKS
        } else {
            self.tail.saturating_sub(1)
        };
        if !active {
            self.route = None;
        }
        // Suppress even a nonzero FF request coalesced just before PCM
        // started. A zero packet is a handoff, not a new rumble selection.
        let stop = self
            .pending
            .is_some_and(|s| s.has_rumble() && s.0[2..4] == [0, 0]);
        if !route.duplex
            && let Some(s) = &mut self.pending
            && s.0[0] & 0x40 != 0
        {
            s.0[6] = 0;
        }
        let ending_duplex = self.route.is_some_and(|r| r.duplex && !route.duplex);
        if ending_duplex
            || (active && self.route != Some(route))
            || ((active || stop) && self.rumble_latched)
        {
            self.enqueue(route.state());
            self.route = Some(route);
        }
        // Final ownership check: even a power-only game packet on an
        // unchanged route must not attenuate the voice coils.
        if (active || stop)
            && let Some(state) = &mut self.pending
        {
            state.restore_pcm();
        }
        audio.voice_active.store(active, Release);
        let config = BtAudioConfig {
            duplex_mic: route.duplex,
            ..Default::default()
        };
        if want_audio {
            let mut pcm = [[0; 2]; 480];
            resample_512_to_480_stereo(&speaker, &mut pcm);
            let mut opus = [0; 200];
            for sample in pcm.iter_mut().flatten() {
                *sample = soft_limit(*sample);
            }
            if let Some((encoder, _)) = &mut self.codecs
                && encoder.encode(&pcm, &mut opus).is_ok()
            {
                let mut packet = [0; 398];
                write_bt_report_36(
                    self.seq,
                    config,
                    &hap,
                    &opus,
                    route.headset,
                    self.pending.as_ref(),
                    &mut packet,
                );
                self.send(w, audio, &packet);
                return;
            }
            audio.stats.errors.fetch_add(1, Relaxed);
        }
        if !active {
            self.flush(w, audio);
        } else if let Some(state) = self.pending {
            let mut packet = [0; 206];
            write_bt_report_33(self.seq, config, &hap, &state, &mut packet);
            self.send(w, audio, &packet);
        } else {
            let mut packet = [0; 142];
            write_bt_report_32(self.seq, config, &hap, None, &mut packet);
            self.send(w, audio, &packet);
        }
    }
}

fn timer() -> io::Result<File> {
    // SAFETY: timerfd_create returns an owned descriptor on success.
    let fd = unsafe { libc::timerfd_create(libc::CLOCK_MONOTONIC, libc::TFD_CLOEXEC) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let file = unsafe { File::from_raw_fd(fd) };
    let interval = libc::timespec {
        tv_sec: 0,
        tv_nsec: TICK_NS as _,
    };
    let spec = libc::itimerspec {
        it_value: interval,
        it_interval: interval,
    };
    // SAFETY: spec lives through the call. No old timer value requested.
    if unsafe { libc::timerfd_settime(fd, 0, &spec, std::ptr::null_mut()) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(file)
}

pub struct BtThread {
    mail: Arc<Mailbox>,
    audio: Arc<Audio>,
    join: Option<thread::JoinHandle<()>>,
}
impl BtThread {
    pub fn start(mut writer: File, audio: Arc<Audio>) -> io::Result<Self> {
        let mail = Arc::new(Mailbox::default());
        let queue = mail.clone();
        let shared = audio.clone();
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        let join = thread::Builder::new()
            .name("bt-pacer".into())
            .spawn(move || {
                let mut pacer = BtPacer::new();
                let mut timer = match timer() {
                    Ok(timer) => timer,
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        return;
                    }
                };
                shared.opus_available.store(pacer.codecs.is_some(), Release);
                let _ = tx.send(Ok(()));
                #[cfg(not(test))]
                crate::linux::rt::promote();
                let mut fds = [timer.as_raw_fd(), shared.bt_wake.fd()].map(|fd| libc::pollfd {
                    fd,
                    events: libc::POLLIN,
                    revents: 0,
                });
                loop {
                    // SAFETY: both descriptors remain owned for the duration of poll.
                    if unsafe { libc::poll(fds.as_mut_ptr(), 2, -1) } < 0 {
                        if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                            continue;
                        }
                        break;
                    }
                    if queue.stop.load(Acquire) {
                        break;
                    }
                    if fds[1].revents != 0 {
                        shared.bt_wake.clear();
                        let mut led = OutputState47::default();
                        led.0[1] = 3;
                        led.0[8] = u8::from(shared.muted.load(Acquire));
                        led.0[9] = led.0[8] << 4;
                        // Leave game feedback in the mailbox until the tick
                        // can arbitrate PCM and an active trigger test.
                        pacer.enqueue(led);
                        pacer.flush(&mut writer, &shared);
                    }
                    if fds[0].revents != 0 {
                        // Collapse missed periods rather than bursting stale reports.
                        if timer.read_exact(&mut [0; 8]).is_err() {
                            break;
                        }
                        pacer.tick(&mut writer, &queue, &shared);
                    }
                }
                pacer.take_state(&queue);
                pacer.flush(&mut writer, &shared);
                shared.bt_wake.clear();
                shared.voice_active.store(false, Release);
            })?;
        rx.recv().map_err(io::Error::other)??;
        Ok(Self {
            mail,
            audio,
            join: Some(join),
        })
    }
    pub fn state(&self, body: OutputState47) {
        self.mail.submit(body);
    }
    pub fn duplex(&self) -> bool {
        self.audio.mic_enabled()
    }
    pub fn mic(&self, report: &[u8]) -> bool {
        if let Some(packet) = extract_bt_mic_d4_subpacket(report) {
            if self.audio.mic_enabled()
                && report.len() == 78
                && proto::crc32_bt(proto::BT_INPUT, &report[..74]).to_le_bytes() == report[74..]
                && let Ok(bytes) = packet.try_into()
            {
                self.mail.mic.force_push(bytes);
            }
            return true;
        }
        false
    }
}
impl Drop for BtThread {
    fn drop(&mut self) {
        self.mail.stop.store(true, Release);
        self.audio.bt_wake.signal();
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

#[cfg(test)]
mod tests;
