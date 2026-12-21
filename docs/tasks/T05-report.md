# T05 — iNiR DualFusion plugin

Implemented under `ui/inir-plugin/`. No Rust or host configuration changes.

- `Panel.qml:30–56` keeps a passive game overlay separate from the on-demand flyout. `components/DualOrb.qml:154–258` uses a Canvas aperture texture, animated scene-graph transforms, rolling glyphs and a hover protocol arc.
- `DualFusionService.qml:39–70,150–190` streams NDJSON directly over the XDG socket, re-subscribes after backoff, and requests telemetry/BT debug only while diagnostics are open. Speaker chime uses T03's `speaker_test` extension (`crates/dualfusion-daemon/src/control.rs:26`), not an invented v1 test kind.
- `components/DiagnosticsDrawer.qml:55–190` and `components/SettingsDrawer.qml:31–123` provide live diagnostics, tests and tabbed settings. Deadzone circle, touch mirroring and accelerometer visibility are local display preferences; v1 `ProfileDto` has no corresponding mapping fields (`crates/dualfusion-ipc/src/lib.rs:238`).

## Verification from repository root

```console
$ python3 -m json.tool ui/inir-plugin/plugin.json >/dev/null
$ ui/inir-plugin/check-qml.sh
PASS manifest + passive overlay contract
PASS Qt syntax: 9 QML files
$ python3 -B ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond
PASS v1: 13 operations + speaker_test, modes, topics, test kinds, NDJSON framing
DEBUG qml: state dualsense 1000
DEBUG qml: mode + mute + audio + rumble + speaker; telemetry + bt_debug 128 0
DEBUG qml: radial open center
DEBUG qml: PASS radial close + diagnostics teardown
```

All exited successfully. Qt's standalone `qmllint` warns about host-provided `qs`/GlobalStates and runtime-created PanelWindow; `qmlformat` parsed every file. The IPC check used the actual service and mock binary in a private runtime directory. A separate daemon restart probe confirmed reconnection and telemetry resubscription.

A virtual KWin/Quickshell smoke test with a focused-screen stub traced the radial surface requesting `set_keyboard_interactivity(0)`, `set_exclusive_zone(-1)` and an empty input region (`components/RadialOverlay.qml:18–32`). KWin lacked a render device. Separately inspected software-rendered flyout, drawers and wheel using temporary ordinary Qt windows. Live iNiR/Niri, fullscreen focus behavior, GPU performance and physical hardware were not verified.

**Latency limitation:** the plugin does not poll. The current daemon schedules state at 250 ms and radial at 16 ms on a 4 ms tick (`crates/dualfusion-daemon/src/ipc_server.rs:120–125,193,220–226`). It cannot guarantee the requested <2 ms event delivery without a daemon-side change.
