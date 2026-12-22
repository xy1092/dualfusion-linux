# T15 — iNiR visual and UX polish

Paths below are relative to `ui/inir-plugin/`.

- `Panel.qml:268,333,466`: standard and compact home views retain DualOrb and polling controls. Drawers use a one-line device/mode/battery/poll strip and up to 560 px of scroll space. Tighter spacing keeps the diagnostics tests in view (`components/DiagnosticsDrawer.qml:18`).
- `Panel.qml:474`: size the viewport from the active drawer and stop scrolling on tab changes. Feel, Settings and Mapping already used visible sibling layouts, not StackLayout (`components/FeelDrawer.qml:182`, `components/SettingsDrawer.qml:217`, `components/MappingDrawer.qml:98`).
- `components/SettingsDrawer.qml:28,53,109,374`: group adjacent operations, retain the newest timestamp, show ×N, and summarize controls, axes, buttons and key masks. Ignore only sequence and sensor clock counters when comparing frames. Original IPC records remain available on expansion.
- `DualFusionService.qml:38,399`: A2H low-pass starts and reconnects at the validated 300 Hz ceiling.
- `DualFusionService.qml:57` and `Panel.qml:21,50`: a rising quick-remap warning opens Mapping once. The banner still shows unrelated warnings.

## Verification

```text
./ui/inir-plugin/check-qml.sh  → exit 0
PASS manifest + passive overlay contract + int property guard
PASS Qt syntax: 14 QML files
./ui/inir-plugin/check-qml.sh --full-load  → exit 0
DEBUG qml: PASS full Panel.qml + six drawers + HUD + radial + grouped logs + compact + R1 remap
python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond  → exit 0
PASS v1: 13 operations + speaker_test, modes, topics, test kinds, NDJSON framing
DEBUG qml: PASS radial close + diagnostics teardown
```

Real Quickshell on isolated niri/Weston with the mock daemon: 0 runtime warnings/errors. Added regression checks for tab geometry, log grouping/labels and simulated R1 warning edges (`check-qml.sh:97,107,125`). All 15 additional layout measurements matched the visible content and viewport cap. Screenshots confirmed the gyro-off, trigger and HUD-anchor views. The standalone IPC test emitted a BreezeLight fallback warning and also passed warning-free with `QT_QPA_PLATFORMTHEME=generic`. Physical R1 input and the live iNiR desktop were not tested.
