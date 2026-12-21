//! Single owner of every physical Bluetooth output and of its rolling sequence.
//! See AkiR1n/DualFusion BluetoothPacer.cs (MIT), especially BuildReport33WithState.
use crate::{
    audio::Audio,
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
};

const TICK_NS: i64 = 10_666_667;

// Only valid fields supersede older updates. In particular, a lightbar-only
// report must not clear a trigger update delivered earlier in this tick.
fn merge(old: &mut OutputState47, new: OutputState47) {
    let a = &mut old.0;
    let b = new.0;
    for (flag, mask, range) in [
        (0, 3, 2..4),
        (0, 4, 10..21),
        (0, 8, 21..32),
        (0, 16, 4..5),
        (0, 32, 5..6),
        (0, 64, 6..7),
        (0, 128, 7..8),
        (1, 1, 8..9),
        (1, 2, 9..10),
        (1, 4, 44..47),
        (1, 16, 43..44),
        (1, 64, 36..37),
        (1, 128, 37..38),
        (38, 2, 41..43),
    ] {
        if b[flag] & mask != 0 {
            a[range.clone()].copy_from_slice(&b[range]);
        }
    }
    if b[1] & 12 != 0 {
        a[1] &= !12;
    }
    for i in [0, 1, 38] {
        a[i] |= b[i];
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
            merge(&mut prev, new);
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
}
impl Tone {
    pub fn start(&mut self, kind: Option<TestKind>, ms: u32) {
        self.phase = 0.0;
        self.remaining = ms as usize * 48;
        self.kind = kind;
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
        b[6] = if self.muted { 0 } else { 64 };
        b[8] = u8::from(self.muted);
        b[9] = b[8] << 4;
        b[37] = 2;
        b[38] = 2;
        state
    }
}

struct BtPacer {
    seq: u8,
    encoder: Encoder<2>,
    decoder: Decoder<1>,
    left: BiquadLpf,
    right: BiquadLpf,
    pending: Option<OutputState47>,
    route: Option<Route>,
    tone: Tone,
    pulse_ticks: u32,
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
    fn new() -> Result<Self, i32> {
        Ok(Self {
            seq: 0,
            encoder: Encoder::new()?,
            decoder: Decoder::new()?,
            left: BiquadLpf::default(),
            right: BiquadLpf::default(),
            pending: None,
            route: None,
            tone: Tone::default(),
            pulse_ticks: 0,
            restore: OutputState47::default(),
            tail: 0,
        })
    }
    fn enqueue(&mut self, state: OutputState47) {
        if let Some(old) = &mut self.pending {
            merge(old, state);
        } else {
            self.pending = Some(state);
        }
    }
    fn take_state(&mut self, mail: &Mailbox) {
        if let Some(state) = mail.state.pop() {
            merge(&mut self.restore, state);
            self.enqueue(state);
        }
    }
    fn send(&mut self, w: &mut impl Write, audio: &Audio, packet: &[u8]) {
        if matches!(w.write(packet),Ok(n) if n==packet.len()) {
            self.seq = self.seq.wrapping_add(1);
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
            if self.decoder.decode(&bytes, &mut pcm).is_ok() {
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
        let route = Route {
            volume: audio.volume.load(Relaxed),
            headset: audio.headset.load(Relaxed),
            duplex: audio.mic_enabled(),
            muted: audio.muted.load(Acquire),
        };
        self.microphone(mail, audio, route.duplex);
        if let Some((kind, ms)) = audio.tests.pop() {
            if kind == Some(TestKind::Triggers) {
                self.pulse_ticks = (u64::from(ms) * 1_000_000).div_ceil(TICK_NS as u64) as u32 + 1;
            } else {
                self.tone.start(kind, ms);
            }
        }
        if paused {
            self.tone.remaining = 0;
            self.pulse_ticks = self.pulse_ticks.min(1);
        }
        if self.pulse_ticks != 0 {
            self.pulse_ticks -= 1;
            let mut state = OutputState47::default();
            let effect = if self.pulse_ticks > 0 {
                Effect::MultiFeedback { strengths: [8; 10] }
            } else {
                Effect::Off
            };
            state.left_trigger(effect).right_trigger(effect);
            if self.pulse_ticks == 0 {
                for (mask, offset) in [(4, 10), (8, 21)] {
                    if self.restore.0[0] & mask != 0 {
                        state.0[offset..offset + 11]
                            .copy_from_slice(&self.restore.0[offset..offset + 11]);
                    }
                }
            }
            self.enqueue(state);
        }
        let mut speaker = [[0; 2]; 512];
        let mut haptics = [[0; 2]; 512];
        let gain = i32::from(audio.rumble.load(Relaxed));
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
        let want_audio = route.volume > 0 && got;
        let active =
            want_audio || hap.iter().any(|&v| v != 0) || route.duplex || (got && route.volume == 0);
        if active {
            self.tail = 12;
            if let Some(state) = &mut self.pending
                && state.0[2..4] == [0, 0]
            {
                state.0[0] &= !3;
            }
            if self.route != Some(route) {
                self.enqueue(route.state());
                self.route = Some(route);
            }
        } else if self.tail == 0 {
            self.route = None;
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
            if self.encoder.encode(&pcm, &mut opus).is_ok() {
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
        if !active && (self.pending.is_some() || self.tail == 0) {
            self.flush(w, audio);
        } else if let Some(state) = self.pending {
            let mut packet = [0; 206];
            write_bt_report_33(self.seq, config, &hap, &state, &mut packet);
            self.send(w, audio, &packet);
        } else {
            if !active {
                self.tail -= 1;
            }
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
                let init = BtPacer::new()
                    .map_err(|e| io::Error::other(format!("libopus init: {e}")))
                    .and_then(|p| Ok((p, timer()?)));
                let (mut pacer, mut timer) = match init {
                    Ok(pair) => pair,
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        return;
                    }
                };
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
                        pacer.take_state(&queue);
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
