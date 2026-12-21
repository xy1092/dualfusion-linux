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
            target: Mutex::new(MuteTarget::Controller),
            quit: AtomicBool::new(false),
        }),
        filter: UnsafeCell::new(None),
        tone: UnsafeCell::new(Tone::default()),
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
    bridge.mute(&MuteTarget::Controller, false);
    until(|| {
        node("dualfusion.mic")?["info"]["params"]["Props"]
            .as_array()?
            .iter()
            .any(|p| p["mute"] == false)
            .then_some(())
    });
    assert!(!audio.muted.load(Acquire));
    println!("observed controller unmute");
    bridge.bind(&MuteTarget::NamedTarget("dualfusion.mic".into()));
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
