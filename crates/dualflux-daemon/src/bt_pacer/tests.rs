use super::*;
use crate::opus_codec::mic_fixture;

#[derive(Default)]
struct Writer(Vec<Vec<u8>>);
impl Write for Writer {
    fn write(&mut self, packet: &[u8]) -> io::Result<usize> {
        let size = match packet[0] {
            0x31 => 78,
            0x32 => 142,
            0x33 => 206,
            0x36 => 398,
            _ => panic!("unknown report"),
        };
        assert_eq!(packet.len(), size);
        assert_eq!(packet[1], (self.0.len() as u8) << 4);
        if packet[0] != 0x31 {
            assert_eq!(packet[10], self.0.len() as u8);
        }
        assert_eq!(
            proto::crc32_bt(0xa2, &packet[..size - 4]).to_le_bytes(),
            packet[size - 4..]
        );
        self.0.push(packet.to_vec());
        Ok(size)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn setup() -> (BtPacer, Audio, Mailbox, Writer) {
    (
        BtPacer::new(),
        Audio::default(),
        Mailbox::default(),
        Writer::default(),
    )
}
fn push(a: &Audio, frame: [i16; 4]) {
    for _ in 0..512 {
        a.playback.push(frame).unwrap();
    }
}

#[test]
fn haptics_tone_tracks_voice_coil_resonance() {
    let mut tone = Tone {
        kind: Some(TestKind::HapticsBoth),
        remaining: 4800,
        ..Default::default()
    };
    let mut peak = 0;
    let mut crossings = 0;
    let mut previous = 0;
    while let Some([l, r, left, right]) = tone.sample() {
        assert_eq!((l, r, left), (0, 0, right));
        peak = peak.max(left);
        if previous <= 0 && left > 0 {
            crossings += 1;
        }
        previous = left;
    }
    assert_eq!(crossings, 9);
    assert!((27990..=28000).contains(&peak));
}

#[test]
fn state_haptics_audio_volume_zero_sequence_and_crc() {
    let (mut p, a, m, mut w) = setup();
    p.tick(&mut w, &m, &a);
    assert!(w.0.is_empty());
    let mut s = OutputState47::default();
    s.left_trigger(Effect::Raw([7; 11]));
    m.submit(s);
    let mut led = OutputState47::default();
    led.lightbar([40, 50, 60]);
    m.submit(led);
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[0][0], 0x31);
    assert_eq!(&w.0[0][24..35], &[7; 11]);
    assert_eq!(&w.0[0][47..50], &[40, 50, 60]);
    m.submit(s);
    m.submit(led);
    push(&a, [0, 0, 16000, -16000]);
    p.tick(&mut w, &m, &a);
    let h = &w.0[1];
    assert_eq!(h[0], 0x33);
    assert_eq!(h[11..13], [0x90, 63]);
    assert_eq!(h[34..45], [7; 11]);
    assert_eq!((h[13 + 38] & 2, h[13 + 41]), (2, 2));
    assert_eq!(h[57..60], [40, 50, 60]);
    assert_eq!(h[60..76], [0; 16]);
    assert_eq!(h[76..78], [0x92, 64]);
    assert!(h[78..142].iter().any(|&x| x != 0));
    assert_eq!(h[142..202], [0; 60]);
    push(&a, [0, 0, 16000, 0]);
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[2][0], 0x32);
    assert_eq!(w.0[2][77..138], [0; 61]);
    m.submit(s);
    m.submit(led);
    a.headset.store(true, Release);
    push(&a, [14000, 6000, 0, 0]);
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[3][0], 0x36);
    assert_eq!(w.0[3][34..45], [7; 11]);
    assert_eq!(w.0[3][142..144], [0x96, 200]);
    let mut pcm = [[0; 2]; 480];
    Decoder::<2>::new()
        .unwrap()
        .decode(&w.0[3][144..344], &mut pcm)
        .unwrap();
    assert!(peak(&pcm) > 0);
    a.volume.store(0, Release);
    for _ in 0..20 {
        push(&a, [10000, 5000, 7000, 8000]);
        p.tick(&mut w, &m, &a);
    }
    assert_eq!(w.0[4][0], 0x33); // volume transition owns a routing update
    assert!(w.0[5..].iter().all(|p| p[0] == 0x32));
    assert_eq!(a.stats.snapshot().packets_36, 1);
    assert_eq!(a.stats.snapshot().packets_32, 22);
}

#[test]
fn built_in_generators_and_trigger_release() {
    for kind in [
        TestKind::HapticsLeft,
        TestKind::HapticsRight,
        TestKind::HapticsBoth,
    ] {
        let (mut p, a, m, mut w) = setup();
        a.queue_test(Some(kind), 100);
        p.tick(&mut w, &m, &a);
        p.tick(&mut w, &m, &a);
        let h = &w.0[1];
        assert_eq!(h[0], 0x32);
        assert_eq!(
            h[13..77].iter().step_by(2).any(|&v| v != 0),
            kind != TestKind::HapticsRight
        );
        assert_eq!(
            h[14..77].iter().step_by(2).any(|&v| v != 0),
            kind != TestKind::HapticsLeft
        );
    }
    let (mut p, a, m, mut w) = setup();
    a.queue_test(None, 50);
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[0][0], 0x36);
    assert_eq!(w.0[0][142], 0x93);
    assert!(a.stats.snapshot().audio_peak_pct > 0);
    let (mut p, a, m, mut w) = setup();
    a.queue_test(Some(TestKind::Triggers), 1000);
    p.tick(&mut w, &m, &a);
    p.pulse_until = Some(Instant::now());
    p.tick(&mut w, &m, &a);
    assert_eq!((w.0[0][13], w.0[0][24]), (0x21, 0x21));
    assert_eq!((w.0[1][13], w.0[1][24]), (5, 5));
}

#[test]
fn microphone_downmix_mute_and_mux() {
    let (mut p, a, m, mut w) = setup();
    a.mic_streaming.store(true, Release);
    m.mic.push(mic_fixture()).unwrap();
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[0][4], 0xff);
    assert_eq!(a.microphone.len(), 480);
    assert!(a.stats.snapshot().mic_peak_pct > 0);
    a.set_mute(true, true);
    m.mic.push(mic_fixture()).unwrap();
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[1][4], 0xfe);
    assert_eq!(a.stats.snapshot().mic_packets, 1);
    assert_eq!(a.stats.snapshot().mic_peak_pct, 0);
}

#[test]
fn failed_write_preserves_state_and_sequence() {
    let (mut p, a, m, mut w) = setup();
    m.submit(OutputState47([7; 47]));
    p.tick(&mut &mut [0u8; 0][..], &m, &a);
    assert_eq!(a.stats.snapshot().write_errors, 1);
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[0][3..50], [7; 47]);
}

#[test]
fn timerfd_owner_services_hid_mute_and_crc_checked_mic() {
    use std::{
        os::{fd::OwnedFd, unix::net::UnixDatagram},
        time::{Duration, Instant},
    };
    let (tx, rx) = UnixDatagram::pair().unwrap();
    rx.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let audio = Arc::<Audio>::default();
    let bt = BtThread::start(File::from(OwnedFd::from(tx)), audio.clone()).unwrap();
    let mut body = OutputState47::default();
    body.lightbar([3, 5, 7]);
    bt.state(body);
    let mut bytes = [0; 398];
    let n = rx.recv(&mut bytes).unwrap();
    assert_eq!(n, 78);
    assert_eq!(bytes[..3], [0x31, 0, 0x10]);
    assert_eq!(bytes[47..50], [3, 5, 7]);
    audio.set_mute(true, true);
    assert_eq!(rx.recv(&mut bytes).unwrap(), 78);
    assert_eq!(bytes[1], 0x10);
    assert_eq!(&bytes[11..13], &[1, 16]);
    audio.set_mute(false, true);
    audio.mic_streaming.store(true, Release);
    let mut report = [0; 78];
    report[..3].copy_from_slice(&[0x31, 0x10, 0x47]);
    report[3..74].copy_from_slice(&mic_fixture());
    let crc = proto::crc32_bt(proto::BT_INPUT, &report[..74]).to_le_bytes();
    report[74..].copy_from_slice(&crc);
    report[74] ^= 1;
    assert!(bt.mic(&report));
    assert_eq!(bt.mail.mic.len(), 0);
    report[74] ^= 1;
    assert!(bt.mic(&report));
    let start = Instant::now();
    while audio.microphone.len() != 480 {
        assert!(start.elapsed() < Duration::from_secs(2));
        rx.recv(&mut bytes).unwrap();
    }
    assert_eq!(audio.stats.snapshot().mic_packets, 1);
    drop(bt);
}

#[test]
fn steady_codec_and_pacer_have_no_rust_allocations() {
    let (mut p, a, m, _) = setup();
    let mut buf = [0u8; 398];
    let count = allocation_counter::measure(|| {
        for _ in 0..20 {
            push(&a, [4000, -3000, 3000, -4000]);
            p.tick(&mut buf.as_mut_slice(), &m, &a);
        }
    });
    assert_eq!(count.count_total, 0);
    assert_eq!(buf[0], 0x36);
}

#[test]
fn backlog_keeps_latest_two_quad_blocks_and_soft_knee_is_transparent() {
    let a = Audio::default();
    for i in 0..4 {
        push(&a, [i; 4]);
    }
    trim_backlog(&a.playback);
    assert_eq!(a.playback.len(), 2048);
    push(&a, [4; 4]);
    let count = allocation_counter::measure(|| trim_backlog(&a.playback));
    assert_eq!(count.count_total, 0);
    assert_eq!(a.playback.len(), 1024);
    for i in [3, 4] {
        for _ in 0..512 {
            assert_eq!(a.playback.pop(), Some([i; 4]));
        }
    }
    for sample in [-23000, -1, 0, 1, 23000] {
        assert_eq!(soft_limit(sample), sample);
    }
    assert!(soft_limit(i16::MAX) < i16::MAX);
    assert!(soft_limit(i16::MAX) > soft_limit(30000));
    assert_eq!(soft_limit(-30000), -soft_limit(30000));
}

#[test]
fn speaker_holds_through_short_silences_then_exits_opus() {
    let (mut p, a, m, mut w) = setup();
    push(&a, [10000, 0, 0, 0]);
    p.tick(&mut w, &m, &a);
    for _ in 0..HOLD_TICKS {
        p.tick(&mut w, &m, &a);
    }
    assert_eq!(w.0.len(), usize::from(HOLD_TICKS) + 1);
    assert!(w.0.iter().all(|packet| packet[0] == 0x36));
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0.last().unwrap()[0], 0x32);
}

#[test]
fn opus_init_failure_keeps_state_and_haptics_without_duplex() {
    let mut p = BtPacer::with_codecs(Err(-1));
    let (a, m, mut w) = (Audio::default(), Mailbox::default(), Writer::default());
    a.mic_streaming.store(true, Release);
    m.mic.push(mic_fixture()).unwrap();
    let mut led = OutputState47::default();
    for i in 1..=3 {
        led.lightbar([i, 2, 3]);
        m.submit(led);
        push(&a, [9000, 9000, 8000, -8000]);
        p.tick(&mut w, &m, &a);
        let packet = w.0.last().unwrap();
        assert_eq!((packet[0], packet[4]), (0x33, 0xfe));
        assert_eq!(packet[57..60], [i, 2, 3]);
        assert!(packet[78..142].iter().any(|&v| v != 0));
    }
    push(&a, [0, 0, 8000, -8000]);
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[3][0], 0x32);
    assert!(a.microphone.is_empty());
}

#[test]
fn enhanced_rumble_to_pcm_reinitializes_route_without_motor_bits() {
    let (mut p, a, m, mut w) = setup();
    let mut game = OutputState47::default();
    game.0[38] = 4;
    game.0[2..4].copy_from_slice(&[180, 100]);
    m.submit(game);
    p.tick(&mut w, &m, &a);
    assert!(p.rumble_latched);
    assert_eq!(w.0[0][5..7], [180, 100]);
    m.submit(game);
    push(&a, [0, 0, 16000, -16000]);
    p.tick(&mut w, &m, &a);
    assert!(!p.rumble_latched);
    assert_eq!(w.0[1][0], 0x33);
    let state = &w.0[1][13..60];
    assert_eq!(state[0], 0xf0);
    assert_eq!(state[1] & 0x40, 0x40);
    assert_eq!(state[38] & 4, 0);
    assert_eq!(state[2..4], [0, 0]);
    assert_eq!(state[36], 0);
    assert_eq!(state[6], 0);
}

#[test]
fn second_audio_packet_masks_game_power_attenuation() {
    let (mut p, a, m, mut w) = setup();
    push(&a, [10000, 0, 0, 0]);
    p.tick(&mut w, &m, &a);
    let mut game = OutputState47::default();
    game.0[1] = 0x40;
    game.0[36] = 0x77;
    m.submit(game);
    push(&a, [10000, 0, 0, 0]);
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[1][0], 0x36);
    assert_eq!(w.0[1][11..13], [0x90, 63]);
    let body = &w.0[1][13..60];
    assert_eq!((body[1] & 0x40, body[36]), (0x40, 0));
}

#[test]
fn rear_tail_owns_motors_and_counts_down_even_with_continuous_state() {
    let (mut p, a, m, mut w) = setup();
    push(&a, [0, 0, 10000, -10000]);
    p.tick(&mut w, &m, &a);
    // Start from the first silent decimated block, without filter ringing.
    p.left = BiquadLpf::default();
    p.right = BiquadLpf::default();
    let mut game = OutputState47::default();
    game.rumble(180, 120);
    for left in (0..HOLD_TICKS).rev() {
        m.submit(game);
        p.tick(&mut w, &m, &a);
        let packet = w.0.last().unwrap();
        assert_eq!(packet[0], 0x33);
        assert_eq!(packet[13] & 3, 0);
        assert_eq!(packet[15..17], [0, 0]);
        assert!(a.voice_active.load(Acquire));
        assert_eq!(p.tail, left);
    }
    m.submit(game);
    p.tick(&mut w, &m, &a);
    let packet = w.0.last().unwrap();
    assert_eq!(packet[0], 0x31);
    assert_eq!(packet[5..7], [180, 120]);
    assert!(!a.voice_active.load(Acquire));
}

#[test]
fn bt_test_expires_by_clock_and_disconnect_discards_tone_and_tail() {
    let (mut p, a, m, mut w) = setup();
    a.queue_test(None, 1000);
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[0][0], 0x36);
    assert!(p.tone.remaining > 0);
    p.tone.until = Some(Instant::now());
    p.tick(&mut w, &m, &a);
    assert_eq!(a.stats.peaks[1].load(Relaxed), 0);
    assert_eq!(p.tone.remaining, 0);

    a.queue_test(Some(TestKind::HapticsBoth), 1000);
    p.tick(&mut w, &m, &a);
    assert!(a.stats.peaks[0].load(Relaxed) > 0);
    a.connect(0);
    a.connect(crate::audio::BT);
    p.tick(&mut w, &m, &a);
    assert_eq!((p.tail, p.audio_tail, p.tone.remaining), (0, 0, 0));
    assert!(!a.voice_active.load(Acquire));
    assert_eq!(a.stats.peaks[0].load(Relaxed), 0);
}

#[test]
fn late_test_delivery_only_plays_the_unexpired_samples() {
    use std::time::Duration;
    let a = Audio::default();
    a.queue_test(None, 1000);
    let test = a.tests.pop().unwrap();
    let mut tone = Tone::default();
    tone.start(test, test.until - Duration::from_millis(1));
    assert_eq!(tone.remaining, 48);
    tone.begin_block(&a, test.until);
    assert_eq!(tone.sample(), None);
    a.tests.push(test).unwrap();
    assert!(a.next_test(0, test.until).is_none());
}

#[test]
fn zero_volume_speaker_test_temporarily_routes_audible_opus() {
    let (mut p, a, m, mut w) = setup();
    a.volume.store(0, Release);
    a.queue_test(None, 1000);
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[0][0], 0x36);
    assert!(w.0[0][13 + 5] > 0);
    assert!(a.stats.peaks[1].load(Acquire) > 0);
    assert_eq!(a.volume.load(Acquire), 0);
    p.tone.until = Some(Instant::now());
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[1][0], 0x33);
    assert_eq!(w.0[1][13 + 5], 0);
}
