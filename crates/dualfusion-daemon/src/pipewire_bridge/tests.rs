use super::*;
use dualfusion_core::Profile;
use std::{
    process::Command,
    time::{Duration, Instant},
};

fn callbacks() -> Callbacks {
    Callbacks {
        audio: Arc::default(),
        control: Arc::new(BridgeControl {
            target: Mutex::new((MuteTarget::Controller, MicRequest::default())),
            quit: AtomicBool::new(false),
        }),
        filter: UnsafeCell::new(None),
        tone: UnsafeCell::new(Tone::default()),
        rear_hold: UnsafeCell::new(0),
    }
}

#[test]
fn ring_order_tap_usb_rear_only_and_mic_mute() {
    let c = callbacks();
    let a = &c.audio;
    a.connect(BT);
    let mut quad = [1i16, 2, 3, 4, -1, -2, -3, -4];
    let mut input = [[8000i16, -8000]; 256];
    let mut output = [[0i16; 4]; 256];
    let mut mono = [0i16; 4];
    let mut config = Profile::default().audio_to_haptics;
    config.enabled = true;
    a.filters.push(AudioToHaptics::new(&config)).ok().unwrap();
    a.tapping.store(true, Release);
    let info = allocation_counter::measure(|| {
        // SAFETY: same frame capacities and channel order as the native shim.
        unsafe {
            df_process(&c, 0, quad.as_mut_ptr(), 2);
            assert_eq!(a.playback.pop(), Some([1, 2, 3, 4]));
            assert_eq!(a.playback.pop(), Some([-1, -2, -3, -4]));
            df_notify(&c, 1, true);
            a.microphone.push(5000).unwrap();
            df_process(&c, 1, mono.as_mut_ptr(), 4);
            assert_eq!(mono, [5000, 0, 0, 0]);
            df_notify(&c, 2, true);
            a.microphone.push(99).unwrap();
            df_process(&c, 1, mono.as_mut_ptr(), 4);
            assert_eq!(mono, [0; 4]);
            df_process(&c, 2, input.as_mut_ptr().cast(), 256);
            assert_eq!(a.tap.len(), 256);
            a.connect(USB);
            df_process(&c, 3, output.as_mut_ptr().cast(), 256);
        }
    });
    assert_eq!(info.count_total, 0);
    assert!(a.voice_active.load(Acquire));
    assert!(output.iter().all(|v| v[..2] == [0, 0]));
    assert!(output.iter().any(|v| v[2] > 1000 && v[3] < -1000));
}

fn dump() -> serde_json::Value {
    let data = Command::new("pw-dump").output().unwrap();
    assert!(
        data.status.success(),
        "{}",
        String::from_utf8_lossy(&data.stderr)
    );
    serde_json::from_slice(&data.stdout).unwrap()
}
fn until<T>(mut f: impl FnMut() -> Option<T>) -> T {
    let limit = Instant::now() + Duration::from_secs(4);
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(
            Instant::now() < limit,
            "isolated PipeWire graph transition timed out"
        );
        thread::sleep(Duration::from_millis(20));
    }
}
fn node(name: &str) -> Option<serde_json::Value> {
    dump()
        .as_array()?
        .iter()
        .find(|n| n["info"]["props"]["node.name"] == name)
        .cloned()
}

// Only run against a disposable server in a dedicated runtime directory,
// never against the user's graph. CI without PipeWire uses the callback test.
#[test]
fn isolated_native_graph() {
    let Ok(root) = std::env::var("DUALFUSION_TEST_PIPEWIRE") else {
        return;
    };
    assert_eq!(std::env::var("PIPEWIRE_RUNTIME_DIR").unwrap(), root);
    assert_eq!(std::env::var("XDG_RUNTIME_DIR").unwrap(), root);
    assert!(
        std::path::Path::new(&root)
            .join("df-isolated-test")
            .is_file()
    );
    let audio = Arc::<Audio>::default();
    let mut bridge = NativeBridge::start(audio.clone()).unwrap();
    audio.connect(BT);
    let mut cfg = Profile::default().audio_to_haptics;
    cfg.enabled = true;
    bridge.configure(&cfg, 80);
    for (name, class) in [
        ("dualfusion.sink", "Audio/Sink"),
        ("dualfusion.mic", "Audio/Source"),
        ("dualfusion.monitor", "Stream/Input/Audio"),
    ] {
        let obj = until(|| node(name));
        let props = &obj["info"]["props"];
        assert_eq!(props["media.class"], class);
        assert_eq!(
            props["audio.position"],
            match name {
                "dualfusion.sink" => "FL,FR,RL,RR",
                "dualfusion.mic" => "MONO",
                _ => "FL,FR",
            }
        );
        println!(
            "{} {} id={} positions={}",
            name, class, obj["id"], props["audio.position"]
        );
    }
    let id = node("dualfusion.mic").unwrap()["id"].to_string();
    let status = Command::new("pw-cli")
        .args(["set-param", &id, "Props", "{ mute: true }"])
        .output()
        .unwrap();
    assert!(status.status.success());

    until(|| audio.muted.load(Acquire).then_some(()));
    println!("observed graph mute");
    assert!(
        bridge
            .mic(
                &MuteTarget::NamedTarget("missing-source".into()),
                Some(false)
            )
            .is_err()
    );
    assert!(bridge.mic(&MuteTarget::Controller, None).unwrap());
    assert!(!bridge.mic(&MuteTarget::Controller, Some(false)).unwrap());
    until(|| {
        node("dualfusion.mic")?["info"]["params"]["Props"]
            .as_array()?
            .iter()
            .any(|p| p["mute"] == false)
            .then_some(())
    });
    assert!(!audio.muted.load(Acquire));
    println!("observed controller unmute");
    assert!(
        !bridge
            .mic(&MuteTarget::NamedTarget("dualfusion.mic".into()), None)
            .unwrap()
    );
    audio.set_mute(true, false);
    until(|| {
        node("dualfusion.mic")?["info"]["params"]["Props"]
            .as_array()?
            .iter()
            .any(|p| p["mute"] == true)
            .then_some(())
    });
    cfg.enabled = false;
    bridge.configure(&cfg, 80);
    until(|| node("dualfusion.monitor").is_none().then_some(()));
    drop(bridge);
    until(|| node("dualfusion.sink").is_none().then_some(()));
}

#[test]
fn reconnect_backoff_caps_and_mic_permission_controls_node_flag() {
    assert_eq!(
        [0, 1, 2, 3].map(|n| backoff(n).as_millis()),
        [500, 2000, 5000, 5000]
    );
    let c = callbacks();
    c.audio.connect(BT);
    let mut target = [0; 512];
    let mut flags = || unsafe { df_settings(&c, target.as_mut_ptr(), target.len(), &mut 0) };
    assert_eq!(flags() & 96, 96);
    c.audio.allow_bt_mic.store(false, Release);
    assert_eq!(flags() & 96, 32);
    c.audio.allow_bt_mic.store(true, Release);
    c.audio.opus_available.store(false, Release);
    assert_eq!(flags() & 96, 32);
}

// Opt-in: launch and restart only our own disposable server, never a service.
#[test]
fn isolated_server_restart_restores_all_streams() {
    let Ok(root) = std::env::var("DUALFUSION_TEST_PW_RESTART") else {
        return;
    };
    assert_eq!(std::env::var("PIPEWIRE_RUNTIME_DIR").unwrap(), root);
    assert_eq!(std::env::var("XDG_RUNTIME_DIR").unwrap(), root);
    let socket = std::path::Path::new(&root).join("pipewire-0");
    assert!(!socket.exists());
    struct Server(std::process::Child);
    impl Drop for Server {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let server = || {
        let child = Server(Command::new("pipewire").spawn().unwrap());
        until(|| socket.exists().then_some(()));
        child
    };
    let first = server();
    let audio = Arc::<Audio>::default();
    let mut bridge = NativeBridge::start(audio.clone()).unwrap();
    audio.connect(BT);
    let mut cfg = Profile::default().audio_to_haptics;
    cfg.enabled = true;
    bridge.configure(&cfg, 80);
    let ready = || {
        for name in ["dualfusion.sink", "dualfusion.mic", "dualfusion.monitor"] {
            until(|| node(name));
            println!("connected {name}");
        }
    };
    ready();
    drop(first);
    until(|| (!audio.online.load(Acquire)).then_some(()));
    let second = server();
    until(|| audio.online.load(Acquire).then_some(()));
    ready();
    usb_sink_unity_once(&audio);
    drop(bridge);
    drop(second);
}

fn usb_sink_unity_once(audio: &Audio) {
    let name = "alsa_output.usb-Sony_DualSense_fixture";
    let cli = |args: &[&str]| {
        let result = Command::new("pw-cli").args(args).output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    };
    cli(&[
        "create-node",
        "adapter",
        &format!(
            "{{ factory.name=support.null-audio-sink node.name={name} media.class=Audio/Sink object.linger=true audio.position=[ FL FR RL RR ] }}"
        ),
    ]);
    let id = until(|| node(name))["id"].to_string();
    let expect = |mute: bool, volume: f64| {
        until(|| {
            node(name)?["info"]["params"]["Props"]
                .as_array()?
                .iter()
                .any(|p| {
                    p["mute"] == mute
                        && p["channelVolumes"]
                            == serde_json::json!([volume, volume, volume, volume])
                })
                .then_some(())
        });
    };
    let lower = || {
        cli(&[
            "set-param",
            &id,
            "Props",
            "{ mute: true, channelVolumes: [ 0.125, 0.125, 0.125, 0.125 ] }",
        ])
    };
    lower();
    expect(true, 0.125);
    audio.connect(USB);
    until(|| node("dualfusion.usb"));
    expect(false, 1.0);
    lower();
    audio.connect(0);
    until(|| node("dualfusion.usb").is_none().then_some(()));
    audio.connect(USB);
    until(|| node("dualfusion.usb"));
    expect(true, 0.125);
}

#[test]
fn usb_tone_does_not_resume_after_device_or_stream_disconnect() {
    let c = callbacks();
    let a = &c.audio;
    a.connect(USB);
    let block = || {
        let mut samples = [[0i16; 4]; 256];
        // SAFETY: the test is the sole owner of the callback state and buffer.
        unsafe { df_process(&c, 3, samples.as_mut_ptr().cast(), samples.len()) };
        samples
    };
    for physical in [true, false] {
        a.queue_test(Some(TestKind::HapticsBoth), 1000);
        assert_ne!(block(), [[0; 4]; 256]);
        assert!(a.voice_active.load(Acquire));
        a.queue_test(None, 1000);
        if physical {
            a.connect(0);
            a.connect(USB);
        } else {
            unsafe {
                df_notify(&c, 3, false);
                df_notify(&c, 3, true);
            }
        }
        assert_eq!(block(), [[0; 4]; 256]);
        assert!(!a.voice_active.load(Acquire));
    }
}

#[test]
fn auto_sink_volume_and_usb_speaker_floor_do_not_override_manual_volume() {
    let c = callbacks();
    let a = &c.audio;
    a.connect(USB);
    let mut bridge = NativeBridge {
        audio: a.clone(),
        control: c.control.clone(),
        join: None,
    };
    let cfg = Profile::default().audio_to_haptics;
    unsafe { df_sink_volume(&c, 0.125) };
    bridge.configure(&cfg, -1);
    assert_eq!(a.volume.load(Acquire), 50);
    unsafe { df_sink_volume(&c, -1.0) };
    assert_eq!(a.volume.load(Acquire), 80);
    bridge.configure(&cfg, 0);
    unsafe { df_sink_volume(&c, 1.0) };
    assert_eq!(a.volume.load(Acquire), 0);
    a.queue_test(None, 1000);
    let mut block = [[0i16; 4]; 256];
    unsafe { df_process(&c, 3, block.as_mut_ptr().cast(), 256) };
    assert!(a.usb_speaker_test.load(Acquire));
    assert!(block.iter().any(|v| v[0] > 1000));
    assert!(block.iter().all(|v| v[0].abs() <= 6000 && v[2..] == [0, 0]));
    a.paused.store(true, Release);
    unsafe { df_process(&c, 3, block.as_mut_ptr().cast(), 256) };
    assert!(!a.usb_speaker_test.load(Acquire));
    bridge.configure(&cfg, -1);
    assert_eq!(a.volume.load(Acquire), 100);
}
