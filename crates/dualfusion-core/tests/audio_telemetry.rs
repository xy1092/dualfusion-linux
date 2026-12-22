use dualfusion_core::{MappedOutput, OutputMode, RawFrame, a2h::AudioToHaptics, telemetry::*};
use dualfusion_ipc::AudioToHapticsConfig;
use dualfusion_proto::bt_audio::{BiquadLpf, decimate_512_to_32_haptics};
use std::f32::consts::TAU;

fn config() -> AudioToHapticsConfig {
    AudioToHapticsConfig {
        enabled: true,
        lowpass_hz: 180,
        highpass_hz: Some(25),
        threshold: 0.0,
        gain: 1.0,
        stereo_separation: Some(1.0),
    }
}
fn sine(hz: f32, amplitude: f32) -> Vec<[i16; 2]> {
    (0..12000)
        .map(|i| {
            [
                (amplitude * (TAU * hz * i as f32 / 48000.0).sin()).round() as i16,
                0,
            ]
        })
        .collect()
}
fn response(hz: f32, cfg: AudioToHapticsConfig, amplitude: f32) -> f64 {
    let input = sine(hz, amplitude);
    let mut out = vec![[0; 2]; input.len()];
    AudioToHaptics::new(&cfg).process(&input, &mut out);
    let steady = &out[6000..];
    assert!(steady.iter().all(|f| f[1] == 0));
    (steady.iter().map(|f| f64::from(f[0]).powi(2)).sum::<f64>() / steady.len() as f64).sqrt()
}

#[test]
fn passband_rejects_dc_subbass_and_treble() {
    let cfg = config();
    let bass = response(80.0, cfg, 8000.0);
    assert!(bass > 4800.0 && bass < 5700.0, "80Hz RMS {bass}");
    assert!(response(4000.0, cfg, 8000.0) < bass * 0.005);
    assert!(response(4.0, cfg, 8000.0) < bass * 0.20);
    let mut out = [[0; 2]; 8192];
    AudioToHaptics::new(&cfg).process(&[[20000, -20000]; 8192], &mut out);
    assert_eq!(out.last(), Some(&[0; 2]));
}

#[test]
fn gate_gain_lowpass_limits_and_disabled_silence() {
    let mut cfg = config();
    cfg.threshold = 0.05;
    assert_eq!(response(80.0, cfg, 1000.0), 0.0);
    assert!(response(80.0, cfg, 3000.0) > 1000.0);
    cfg.threshold = 0.0;
    cfg.lowpass_hz = 1;
    let lo = response(200.0, cfg, 5000.0);
    cfg.lowpass_hz = 80;
    assert_eq!(lo, response(200.0, cfg, 5000.0));
    cfg.lowpass_hz = 300;
    let hi = response(200.0, cfg, 5000.0);
    assert!(hi > lo * 4.0);
    cfg.lowpass_hz = 500;
    assert_eq!(hi, response(200.0, cfg, 5000.0));
    cfg.gain = 2.0;
    assert!(response(200.0, cfg, 5000.0) > hi * 1.8);
    cfg.enabled = false;
    let mut out = [[123; 2]; 8];
    AudioToHaptics::new(&cfg).process(&[[100; 2]; 8], &mut out);
    assert_eq!(out, [[0; 2]; 8]);
}

#[test]
fn stereo_blend_block_continuity_soft_clip_and_bt_handoff() {
    let mut cfg = config();
    cfg.stereo_separation = Some(0.0);
    cfg.gain = 100.0;
    let input = sine(80.0, 30000.0);
    let mut whole = vec![[0; 2]; input.len()];
    let mut blocks = whole.clone();
    AudioToHaptics::new(&cfg).process(&input, &mut whole);
    let mut dsp = AudioToHaptics::new(&cfg);
    for (src, dst) in input.chunks(512).zip(blocks.chunks_mut(512)) {
        dsp.process(src, dst);
    }
    assert_eq!(blocks, whole);
    assert!(whole.iter().all(|[l, r]| l == r && *l != i16::MIN));
    assert!(whole.iter().any(|[l, _]| *l > 32000));
    let mut packet = [0; 64];
    decimate_512_to_32_haptics(
        whole[..512].try_into().unwrap(),
        &mut BiquadLpf::default(),
        &mut BiquadLpf::default(),
        &mut packet,
    );
    assert!(packet.iter().any(|s| *s != 0));
    dsp.set_gain(0.0);
    dsp.process(&input, &mut blocks);
    assert!(blocks.iter().all(|f| *f == [0, 0]));
}

#[test]
fn exact_nearest_ranks_rate_jitter_and_buckets() {
    let mut h = LatencyHistogram::default();
    assert_eq!(h.snapshot().stats.hz, 0);
    let mut now = 0;
    h.record(now);
    for us in 1..=100 {
        now += us * 20;
        h.record(now);
    }
    let snap = h.snapshot();
    assert_eq!(snap.intervals, 100);
    assert_eq!(snap.stats.hz, 990);
    assert_eq!(snap.stats.p50_us, 1000);
    assert_eq!(snap.stats.p95_us, 1900);
    assert_eq!(snap.stats.p99_us, 1980);
    assert_eq!(snap.stats.max_us, 2000);
    assert!((snap.jitter_us - 333300.0_f64.sqrt()).abs() < 1e-8);
    assert_eq!(snap.buckets, [12, 13, 25, 25, 25, 0, 0, 0, 0, 0]);
}

#[test]
fn rolling_window_evicts_outliers_and_handles_clock_reset() {
    let mut h = LatencyHistogram::default();
    h.record(100);
    h.record(1);
    h.record(1);
    h.record(50_001);
    assert_eq!(h.snapshot().buckets.last(), Some(&1));
    for i in 1..=WINDOW {
        h.record(50_001 + i as u64 * 1000);
    }
    let snap = h.snapshot();
    assert_eq!(snap.intervals, WINDOW);
    assert_eq!(snap.stats.hz, 1000);
    assert_eq!(snap.stats.max_us, 1000);
    assert_eq!(snap.jitter_us, 0.0);
    assert_eq!(snap.buckets[2], WINDOW as u32);
}

#[test]
fn ops_ring_gated_fifo_and_off_thread_ipc_rendering() {
    let mut ring = OpsLog::<2>::default();
    let entry = |timestamp_us| OpsFrame {
        timestamp_us,
        raw_input: RawFrame::default(),
        mapped_output: MappedOutput::default(),
    };
    ring.record(entry(1), OutputMode::Xbox360, false);
    ring.subscribed = true;
    ring.record(entry(2), OutputMode::Direct, false);
    ring.record(entry(3), OutputMode::Keyboard, true);
    assert_eq!(ring.pop(), None);
    for i in 4..=6 {
        ring.record(entry(i), OutputMode::Keyboard, false);
    }
    assert_eq!(
        ring.iter().map(|v| v.timestamp_us).collect::<Vec<_>>(),
        [5, 6]
    );
    let ipc = ring.pop().unwrap().to_ipc();
    assert_eq!(ipc.timestamp_us, 5);
    assert!(ipc.raw_input.contains("RawFrame") && ipc.mapped_output.contains("MappedOutput"));
    assert_eq!(ring.pop(), Some(entry(6)));
    assert_eq!(ring.pop(), None);
}

#[test]
fn live_gain_threshold_changes_keep_filter_history() {
    let mut cfg = dualfusion_core::Profile::default().audio_to_haptics;
    cfg.enabled = true;
    cfg.threshold = 0.0;
    let mut dsp = AudioToHaptics::new(&cfg);
    let mut output = [[0; 2]; 64];
    dsp.process(&[[16000; 2]; 64], &mut output);
    cfg.gain = 0.75;
    cfg.threshold = 0.001;
    dsp.reconfigure(AudioToHaptics::new(&cfg));
    dsp.process(&[[0; 2]; 64], &mut output);
    assert_ne!(output[0], [0; 2]);
}
