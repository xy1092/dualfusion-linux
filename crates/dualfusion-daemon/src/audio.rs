//! Fixed storage shared by the PipeWire callbacks, HID reader and BT owner.
//! Each PCM queue has one producer and one consumer. FL/FR and RL/RR share a
//! slot so even a full queue cannot change their relative latency.
use crate::opus_codec;
use crossbeam_queue::ArrayQueue;
use dualfusion_core::a2h::AudioToHaptics;
use dualfusion_ipc::{BtDebugSnapshot, TestKind};
use std::{
    fs::File,
    io::{Read, Write},
    os::fd::{AsRawFd, FromRawFd},
    sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering::*},
};

pub const FRAMES: usize = 8192;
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

pub struct Audio {
    pub playback: ArrayQueue<[i16; 4]>,
    pub tap: ArrayQueue<Stereo>,
    pub microphone: ArrayQueue<i16>,
    pub filters: ArrayQueue<AudioToHaptics>,
    pub tests: ArrayQueue<(Option<TestKind>, u32)>,
    pub stats: Counters,
    pub transport: AtomicU8,
    pub volume: AtomicU8,
    pub rumble: AtomicU8,
    pub headset: AtomicBool,
    pub muted: AtomicBool,
    pub request_mute: AtomicBool,
    // Separate permission from PipeWire's stream state and the system mute.
    pub allow_bt_mic: AtomicBool,
    pub mic_streaming: AtomicBool,
    pub paused: AtomicBool,
    pub tapping: AtomicBool,
    pub online: AtomicBool,
    pub usb_available: AtomicBool,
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
            stats: Counters::default(),
            transport: AtomicU8::new(0),
            volume: AtomicU8::new(85),
            rumble: AtomicU8::new(100),
            headset: AtomicBool::new(false),
            muted: AtomicBool::new(false),
            request_mute: AtomicBool::new(false),
            allow_bt_mic: AtomicBool::new(true),
            mic_streaming: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            tapping: AtomicBool::new(false),
            online: AtomicBool::new(false),
            usb_available: AtomicBool::new(false),
            voice_active: AtomicBool::new(false),
            pw_wake: Wake::default(),
            bt_wake: Wake::default(),
            hid_wake: Wake::default(),
        }
    }
}
impl Audio {
    pub fn connect(&self, link: u8) {
        self.transport.store(link, Release);
        if link == 0 {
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
            for _ in 0..self.tests.len() {
                self.tests.pop();
            }
            for level in &self.stats.peaks {
                level.store(0, Relaxed);
            }
        }
        self.pw_wake.signal();
    }
    pub fn mic_enabled(&self) -> bool {
        self.allow_bt_mic.load(Acquire)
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
