//! Fixed storage shared by the PipeWire callbacks, HID reader and BT owner.
//! Each PCM queue has one producer and one consumer. FL/FR and RL/RR share a
//! slot so even a full queue cannot change their relative latency.
use crate::opus_codec;
use crossbeam_queue::ArrayQueue;
use dualfusion_core::a2h::AudioToHaptics;
use dualfusion_ipc::{BtDebugSnapshot, TestKind};
use dualfusion_proto::OutputState47;
use std::{
    fs::File,
    io::{Read, Write},
    os::fd::{AsRawFd, FromRawFd},
    sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering::*},
    time::{Duration, Instant},
};

pub const FRAMES: usize = 8192;

// Trim at the consumer boundary; never split the four channels of a frame.
// Use a length snapshot so a concurrent producer cannot extend the RT loop.
pub fn trim_backlog<T>(queue: &ArrayQueue<T>) {
    let frames = queue.len();
    if frames > 4 * 512 {
        for _ in 0..frames - 2 * 512 {
            queue.pop();
        }
    }
}
pub const USB: u8 = 1;
pub const BT: u8 = 2;
pub type Stereo = [i16; 2];

pub struct Wake(File);
impl Default for Wake {
    fn default() -> Self {
        // SAFETY: eventfd returns a new owned descriptor or -1.
        let fd = unsafe { libc::eventfd(0, libc::EFD_NONBLOCK | libc::EFD_CLOEXEC) };
        assert!(fd >= 0, "eventfd: {}", std::io::Error::last_os_error());
        Self(unsafe { File::from_raw_fd(fd) })
    }
}
impl Wake {
    pub fn signal(&self) {
        let _ = (&self.0).write(&1u64.to_ne_bytes());
    }
    pub fn clear(&self) {
        let _ = (&self.0).read(&mut [0; 8]);
    }
    pub fn fd(&self) -> i32 {
        self.0.as_raw_fd()
    }
}

#[derive(Default)]
pub struct Counters {
    pub packets: [AtomicU64; 4], // 31, 32/33, 36, mic
    pub peaks: [AtomicU8; 3],    // haptic, audio, mic
    pub errors: AtomicU64,
}
impl Counters {
    pub fn snapshot(&self) -> BtDebugSnapshot {
        let [packets_31, packets_32, packets_36, mic_packets] =
            self.packets.each_ref().map(|c| c.load(Relaxed));
        let [haptic_peak_pct, audio_peak_pct, mic_peak_pct] =
            self.peaks.each_ref().map(|c| c.load(Relaxed));
        BtDebugSnapshot {
            packets_31,
            packets_32,
            packets_36,
            mic_packets,
            haptic_peak_pct,
            audio_peak_pct,
            mic_peak_pct,
            opus_version: opus_codec::version().into(),
            write_errors: self.errors.load(Relaxed),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AudioTest {
    pub kind: Option<TestKind>,
    pub until: Instant,
    session: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Route {
    pub volume: u8,
    pub headset: bool,
    pub duplex: bool,
    muted: bool,
}
impl Route {
    pub fn capture(audio: &Audio, duplex: bool) -> Self {
        Self {
            volume: audio.volume.load(Relaxed),
            headset: audio.headset.load(Relaxed),
            duplex,
            muted: audio.muted.load(Acquire),
        }
    }

    pub fn state(self) -> OutputState47 {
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

pub struct Audio {
    pub playback: ArrayQueue<[i16; 4]>,
    pub tap: ArrayQueue<Stereo>,
    pub microphone: ArrayQueue<i16>,
    pub filters: ArrayQueue<AudioToHaptics>,
    pub tests: ArrayQueue<AudioTest>,
    pub session: AtomicU64,
    pub stats: Counters,
    pub transport: AtomicU8,
    pub volume: AtomicU8,
    pub system_volume: AtomicU8,
    pub follow_volume: AtomicBool,
    pub rumble: AtomicU8,
    pub headset: AtomicBool,
    pub muted: AtomicBool,
    pub request_mute: AtomicBool,
    // Separate permission from PipeWire's stream state and the system mute.
    pub allow_bt_mic: AtomicBool,
    pub opus_available: AtomicBool,
    pub mic_streaming: AtomicBool,
    pub paused: AtomicBool,
    pub tapping: AtomicBool,
    pub online: AtomicBool,
    pub usb_available: AtomicBool,
    pub usb_speaker_test: AtomicBool,
    pub voice_active: AtomicBool,
    pub pw_wake: Wake,
    pub bt_wake: Wake,
    pub hid_wake: Wake,
}
impl Default for Audio {
    fn default() -> Self {
        Self {
            playback: ArrayQueue::new(FRAMES),
            tap: ArrayQueue::new(FRAMES),
            microphone: ArrayQueue::new(FRAMES),
            filters: ArrayQueue::new(4),
            tests: ArrayQueue::new(4),
            session: AtomicU64::new(0),
            stats: Counters::default(),
            transport: AtomicU8::new(0),
            volume: AtomicU8::new(80),
            system_volume: AtomicU8::new(80),
            follow_volume: AtomicBool::new(true),
            rumble: AtomicU8::new(100),
            headset: AtomicBool::new(false),
            muted: AtomicBool::new(false),
            request_mute: AtomicBool::new(false),
            allow_bt_mic: AtomicBool::new(true),
            opus_available: AtomicBool::new(true),
            mic_streaming: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            tapping: AtomicBool::new(false),
            online: AtomicBool::new(false),
            usb_available: AtomicBool::new(false),
            usb_speaker_test: AtomicBool::new(false),
            voice_active: AtomicBool::new(false),
            pw_wake: Wake::default(),
            bt_wake: Wake::default(),
            hid_wake: Wake::default(),
        }
    }
}
impl Audio {
    pub fn queue_test(&self, kind: Option<TestKind>, ms: u32) {
        self.tests.force_push(AudioTest {
            session: self.session.load(Acquire),
            kind,
            until: Instant::now() + Duration::from_millis(ms.into()),
        });
    }
    pub fn next_test(&self, session: u64, now: Instant) -> Option<AudioTest> {
        self.tests
            .pop()
            .filter(|t| t.session == session && t.until > now)
    }

    // Callback-owned generators observe this even if disconnect/reconnect
    // happened entirely between two blocks.
    pub fn end_session(&self) {
        self.session.fetch_add(1, AcqRel);
        self.voice_active.store(false, Release);
        self.usb_speaker_test.store(false, Release);
        for _ in 0..self.tests.len() {
            self.tests.pop();
        }
    }

    pub fn connect(&self, link: u8) {
        self.transport.store(link, Release);
        if link == 0 {
            self.end_session();
            self.mic_streaming.store(false, Release);
            for _ in 0..self.playback.len() {
                self.playback.pop();
            }
            for _ in 0..self.microphone.len() {
                self.microphone.pop();
            }
            for _ in 0..self.tap.len() {
                self.tap.pop();
            }
            for level in &self.stats.peaks {
                level.store(0, Relaxed);
            }
        }
        self.pw_wake.signal();
    }
    pub fn mic_enabled(&self) -> bool {
        self.allow_bt_mic.load(Acquire)
            && self.opus_available.load(Acquire)
            && self.mic_streaming.load(Acquire)
            && !self.muted.load(Acquire)
            && !self.paused.load(Acquire)
    }
    pub fn set_mute(&self, muted: bool, from_pw: bool) {
        if self.muted.swap(muted, AcqRel) != muted {
            if !from_pw {
                self.request_mute.store(true, Release);
                self.pw_wake.signal();
            }
            self.hid_wake.signal();
            self.bt_wake.signal();
        }
    }
}
