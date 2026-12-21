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
        BtPacer::new().unwrap(),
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
        a.tests.push((Some(kind), 100)).unwrap();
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
    a.tests.push((None, 50)).unwrap();
    p.tick(&mut w, &m, &a);
    assert_eq!(w.0[0][0], 0x36);
    assert_eq!(w.0[0][142], 0x93);
    assert!(a.stats.snapshot().audio_peak_pct > 0);
    let (mut p, a, m, mut w) = setup();
    a.tests.push((Some(TestKind::Triggers), 10)).unwrap();
    p.tick(&mut w, &m, &a);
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
