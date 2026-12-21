# T04 — Native audio, Bluetooth pacing and foreground monitors

## Delivered

- `crates/dualfusion-daemon/src/pipewire.c:47` and `pipewire_bridge.rs:46`: native PipeWire sink (FL/FR/RL/RR), mono mic source, optional default-sink tap and USB rear-channel output. The existing shell provides libpipewire 1.6.12 and libopus 1.6.1 via pkg-config. No flake, IPC or core changes.
- `bt_pacer.rs:244,357-364,398`: one timerfd writer at 10,666,667 ns, bounded 8192-frame PCM queues, flag-wise state coalescing, test generators and atomic diagnostics. State-only uses 0x31; haptics use 0x32 with **None**, or 0x33 with padded state, matching DualFusion `BluetoothPacer.cs:678-705`. Audio uses 0x36. The v1 `packets_32` counter includes 0x33. The additive codec is in `crates/dualfusion-proto/src/bt_audio.rs:113`.
- `monitors.rs:358`, `control.rs:191`, `overclock.rs:22`: Niri event stream, debounced Steam/Proton detection, process fallback, profile selection and read-only USB endpoint/kernel/measurement diagnostics. CN_PROC is permission-dependent; Steam logs, app scopes and pidfds supply fallback events.
- `dualfusionctl`: `bt-debug`, `poll-info`, `mute-target controller|default|NODE_NAME`, `audio-route speaker|headset`, and A2H gain/filter/gate/separation options. Use `DUALFUSION_USB_SINK` to select an explicit four-channel PipeWire output by node name.

## Verification

```sh
export CARGO_HOME="$PWD/target/cargo-home"
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
```

All commands exited 0. **102 passed, 0 failed, 0 ignored**. No Rust, Clippy or C warnings; Nix noted the uncommitted worktree. The optional T03 disposable ACL test was enabled.

- Real libopus tests (`opus_codec.rs:152,170`): 48 kHz stereo 10 ms CELT-only CBR → 200 bytes → decoded PCM, mono round-trip and a real D4-TOC packet decoded to mono. D4 has the stereo flag, so the uplink fixture encodes duplicate channels and exercises libopus downmix.
- Mock HID and timerfd tests (`bt_pacer/tests.rs:46,166,209`): sequence wrap, CRC, mode selection, volume-zero downgrade, trigger retention, retry, mic, test signals and no Rust heap allocations during steady ticks. Niri socket handshake, focus changes, Steam IDs, USB fixtures and real daemon/CLI mock integration passed.
- Repeated the entire suite against a disposable PipeWire server in a private runtime directory: **102 passed**. The opt-in graph test (`pipewire_bridge/tests.rs:91`) verified the three virtual/capture nodes, channel positions, bidirectional mute, named binding and teardown. The callback test verified rear-only USB routing and mic silence.

No physical DualSense, USB/BT playback or recording, real Steam/Niri desktop, RT scheduling guarantees, actual 1000 Hz polling or sub-millisecond end-to-end LED timing were verified.
