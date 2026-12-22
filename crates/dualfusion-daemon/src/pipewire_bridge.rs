//! Native PipeWire main-loop owner. C handles the SPA PODs and negotiated
//! buffer layouts. Samples crossing the ABI are interleaved signed 16-bit.
#[cfg(test)]
mod tests;

use crate::{
    audio::{Audio, BT, USB},
    bt_pacer::Tone,
    traits::AudioBridge,
};
use dualfusion_core::a2h::AudioToHaptics;
use dualfusion_ipc::{AudioToHapticsConfig, MuteTarget, TestKind};
use std::{
    cell::UnsafeCell,
    ffi::{c_char, c_int},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::*},
    },
    thread,
    time::{Duration, Instant},
};

unsafe extern "C" {
    fn df_pw_init();
    fn df_pw_deinit();
    fn df_pw_run(context: *const std::ffi::c_void, wake: c_int) -> c_int;
}

struct BridgeControl {
    target: Mutex<MuteTarget>,
    quit: AtomicBool,
}
struct Callbacks {
    audio: Arc<Audio>,
    control: Arc<BridgeControl>,
    // Each cell is only touched by the process callback of one stream. The
    // main loop synchronously destroys all streams before returning to Rust.
    filter: UnsafeCell<Option<AudioToHaptics>>,
    tone: UnsafeCell<Tone>,
    rear_hold: UnsafeCell<usize>,
}
pub struct NativeBridge {
    audio: Arc<Audio>,
    control: Arc<BridgeControl>,
    join: Option<thread::JoinHandle<()>>,
}

fn backoff(attempt: usize) -> Duration {
    Duration::from_millis([500, 2000, 5000][attempt.min(2)])
}

impl NativeBridge {
    pub fn start(audio: Arc<Audio>) -> std::io::Result<Self> {
        let control = Arc::new(BridgeControl {
            target: Mutex::new(MuteTarget::Controller),
            quit: AtomicBool::new(false),
        });
        let state = control.clone();
        let shared = audio.clone();
        let join = thread::Builder::new()
            .name("pipewire-loop".into())
            .spawn(move || {
                let ctx = Callbacks {
                    audio: shared,
                    control: state,
                    filter: UnsafeCell::new(None),
                    tone: UnsafeCell::new(Tone::default()),
                    rear_hold: UnsafeCell::new(0),
                };
                // SAFETY: this thread owns the PipeWire lifecycle. Each run
                // synchronously destroys all streams before we retry.
                unsafe { df_pw_init() };
                let mut attempt = 0;
                while !ctx.control.quit.load(Acquire) {
                    let started = Instant::now();
                    let result = unsafe {
                        df_pw_run(std::ptr::from_ref(&ctx).cast(), ctx.audio.pw_wake.fd())
                    };
                    ctx.audio.online.store(false, Release);
                    ctx.audio.mic_streaming.store(false, Release);
                    ctx.audio.usb_available.store(false, Release);
                    ctx.audio.end_session();
                    if ctx.control.quit.load(Acquire) {
                        break;
                    }
                    if started.elapsed() >= Duration::from_secs(5) {
                        attempt = 0;
                    }
                    let delay = backoff(attempt);
                    eprintln!("PipeWire disconnected ({result}); retrying in {delay:?}");
                    thread::park_timeout(delay);
                    attempt = (attempt + 1).min(2);
                }
                unsafe { df_pw_deinit() };
            })?;
        Ok(Self {
            audio,
            control,
            join: Some(join),
        })
    }
}
impl Drop for NativeBridge {
    fn drop(&mut self) {
        self.control.quit.store(true, Release);
        self.audio.pw_wake.signal();
        if let Some(join) = self.join.take() {
            join.thread().unpark();
            let _ = join.join();
        }
    }
}
impl AudioBridge for NativeBridge {
    fn configure(&mut self, config: &AudioToHapticsConfig, speaker_volume: i8) {
        self.audio.volume.store(
            if speaker_volume < 0 {
                85
            } else {
                speaker_volume.min(100) as u8
            },
            Release,
        );
        self.audio.filters.force_push(AudioToHaptics::new(config));
        self.audio.tapping.store(config.enabled, Release);
        self.audio.pw_wake.signal();
    }
    fn bind(&mut self, target: &MuteTarget) {
        *self.control.target.lock().unwrap() = target.clone();
        self.audio.request_mute.store(false, Release);
        self.audio.pw_wake.signal();
    }
    fn mute(&mut self, target: &MuteTarget, muted: bool) {
        *self.control.target.lock().unwrap() = target.clone();
        self.audio.set_mute(muted, false);
        self.audio.request_mute.store(true, Release);
        self.audio.pw_wake.signal();
    }
    fn test(&mut self, kind: Option<TestKind>, duration_ms: u32) -> bool {
        match self.audio.transport.load(Acquire) {
            BT if kind.is_some() || self.audio.opus_available.load(Acquire) => {}
            USB if self.audio.usb_available.load(Acquire) && kind != Some(TestKind::Triggers) => {}
            _ => return false,
        }
        self.audio.queue_test(kind, duration_ms);
        true
    }
}

// The C side passes the same live Callbacks pointer to each callback.
// Only this control callback takes a mutex, on the non-RT main loop.
#[unsafe(no_mangle)]
unsafe extern "C" fn df_settings(
    ctx: *const Callbacks,
    target: *mut c_char,
    capacity: usize,
) -> u32 {
    // SAFETY: C supplies a writable buffer and context for this call.
    let (c, bytes) = unsafe {
        (
            &*ctx,
            std::slice::from_raw_parts_mut(target.cast::<u8>(), capacity),
        )
    };
    c.audio.pw_wake.clear();
    let binding = c.control.target.lock().unwrap();
    let name = match &*binding {
        MuteTarget::Controller => "@controller",
        MuteTarget::DefaultSystemMic => "@default",
        MuteTarget::NamedTarget(s) => s.as_str(),
    };
    let n = name.len().min(bytes.len() - 1);
    bytes[..n].copy_from_slice(&name.as_bytes()[..n]);
    bytes[n] = 0;
    let link = c.audio.transport.load(Acquire);
    u32::from(c.audio.tapping.load(Acquire))
        | (u32::from(link == USB) << 1)
        | (u32::from(c.audio.muted.load(Acquire)) << 2)
        | (u32::from(c.control.quit.load(Acquire)) << 3)
        | (u32::from(c.audio.request_mute.swap(false, AcqRel)) << 4)
        | (u32::from(link == BT) << 5)
        | (u32::from(c.audio.allow_bt_mic.load(Acquire) && c.audio.opus_available.load(Acquire))
            << 6)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn df_notify(ctx: *const Callbacks, kind: u32, value: bool) {
    // SAFETY: shared atomic access only during df_pw_run.
    let a = &unsafe { &*ctx }.audio;
    match kind {
        0 => a.online.store(value, Release),
        1 => a.mic_streaming.store(value, Release),
        2 => a.set_mute(value, true),
        3 => {
            a.usb_available.store(value, Release);
            if !value && a.transport.load(Acquire) == USB {
                a.end_session();
            }
        }
        _ => {}
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn df_process(ctx: *const Callbacks, kind: u32, pcm: *mut i16, frames: usize) {
    // SAFETY: the shim calls with a stack buffer of <=256 whole frames and
    // never concurrently processes the same stream on two threads.
    let c = unsafe { &*ctx };
    let a = &c.audio;
    match kind {
        0 => {
            let data = unsafe { std::slice::from_raw_parts(pcm.cast::<[i16; 4]>(), frames) };
            if a.transport.load(Acquire) == BT {
                for &frame in data {
                    a.playback.force_push(frame);
                }
            }
        }
        1 => {
            let data = unsafe { std::slice::from_raw_parts_mut(pcm, frames) };
            let muted = !a.mic_enabled();
            for v in data {
                let next = a.microphone.pop().unwrap_or(0);
                *v = if muted { 0 } else { next };
            }
        }
        2 => {
            if !a.tapping.load(Acquire) {
                return;
            }
            let filter = unsafe { &mut *c.filter.get() };
            while let Some(next) = a.filters.pop() {
                *filter = Some(next);
            }
            if let Some(filter) = filter {
                let data = unsafe { std::slice::from_raw_parts(pcm.cast::<[i16; 2]>(), frames) };
                let mut out = [[0; 2]; 256];
                filter.process(data, &mut out[..frames]);
                for &pair in &out[..frames] {
                    a.tap.force_push(pair);
                }
            }
        }
        3 => {
            let data = unsafe { std::slice::from_raw_parts_mut(pcm.cast::<[i16; 4]>(), frames) };
            if a.transport.load(Acquire) != USB {
                data.fill([0; 4]);
                return;
            }
            let tone = unsafe { &mut *c.tone.get() };
            let now = Instant::now();
            let hold = unsafe { &mut *c.rear_hold.get() };
            if tone.begin_block(a, now) {
                *hold = 0;
            }
            if let Some(test) = a.next_test(tone.session, now) {
                tone.start(test, now);
            }
            let tap = a.tapping.load(Acquire);
            let gain = i32::from(a.rumble.load(Relaxed).min(100));
            let paused = a.paused.load(Acquire);
            if paused {
                *tone = Tone::default();
                *hold = 0;
            }
            for dst in data {
                let [l, r] = a
                    .tap
                    .pop()
                    .unwrap_or_default()
                    .map(|x| (i32::from(x) * gain / 100) as i16);
                *dst = if paused {
                    [0; 4]
                } else {
                    tone.sample()
                        .unwrap_or(if tap { [0, 0, l, r] } else { [0; 4] })
                };
                if dst[2] != 0 || dst[3] != 0 {
                    *hold = 1536; // 32 ms; avoid relatching rumble at a zero crossing.
                } else {
                    *hold = hold.saturating_sub(1);
                }
            }
            a.voice_active.store(*hold != 0, Release);
        }
        _ => {}
    }
}
