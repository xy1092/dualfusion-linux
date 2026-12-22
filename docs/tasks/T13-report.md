# T13 — iNiR feel, profiles, settings and diagnostics

All implementation paths below are relative to `ui/inir-plugin/`.

- `Panel.qml:21` wires the six-card hub and titles. Only the open settings drawer subscribes to operation logs (`Panel.qml:45`).
- `components/FeelDrawer.qml:42` converts stored effects to trigger DTOs for independent or synced L2/R2 editing. The drawer also covers lighting, Bluetooth audio, A2H, touch, gyro and Flick Stick. Global trigger overrides are remembered only after acknowledgement in this connection: the daemon does not expose them in profile reads.
- `components/ProfilesDrawer.qml:24` supports foreground saves, selection, Niri/Steam/process bindings and confirmed reset/deletion.
- `components/SettingsDrawer.qml:95` provides general, appearance, system health and debug tabs with pausable newest-first logs and a report preview. `DualFusionService.qml:114` pipes the report to `wl-copy` and checks its exit code.
- `components/DiagnosticsDrawer.qml:11`, `:228`, `:267` use per-stick deadzones, local display toggles, BT peaks, Opus/error readouts and five self-tests. Health labels follow the Linux backends: DS4 uses uinput, not uhid.

## Verification

```text
./ui/inir-plugin/check-qml.sh  → exit 0
PASS manifest + passive overlay contract + int property guard
PASS Qt syntax: 14 QML files
./ui/inir-plugin/check-qml.sh --full-load  → exit 0
DEBUG qml: PASS full Panel.qml + six drawers + HUD + radial + logs + compact
python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond  → exit 0
PASS v1: 13 operations + speaker_test, modes, topics, test kinds, NDJSON framing
DEBUG qml: PASS radial close + diagnostics teardown
```

Real Quickshell on nested niri under headless Weston, with an isolated mock daemon and only the host singleton stubbed: 6 drawers visited, 0 runtime warnings/errors (`check-qml.sh:91`). Additional temporary checks passed 14 interaction assertions, captured 10 drawer views and verified the report via isolated `wl-paste`. The standalone IPC test had a BreezeLight fallback warning; it also passed without warnings with `QT_QPA_PLATFORMTHEME=generic`.

**Backend limit:** Both mock audio setters accepted 300 Hz and rejected 301/400 Hz. The UI offers 80–400 Hz; after a rejection it retains the applied value, explains the limit and caps this connection at 300 Hz (`DualFusionService.qml:202`, `components/FeelDrawer.qml:251`). No Rust changes. Physical hardware and the live iNiR desktop were not tested.
