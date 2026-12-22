# T12 — iNiR mapping, axes and status HUD

Implemented in `ui/inir-plugin/` without changing Rust, system configuration, or the existing settings and diagnostics drawers.

- `DualFusionService.qml:84` integrates T11 control requests, active-profile refresh, diagnostics and logs. HUD changes are compared after initial sync (`DualFusionService.qml:109`).
- `Panel.qml:232`, `:385`, `:418` add live compact mode, four navigation cards and bounded scrolling. The existing IPC entry points remain at `Panel.qml:525`.
- `components/StatusHud.qml:9` and `components/RadialOverlay.qml:14` provide passive anchored overlays. The wheel supports rumble, speaker follow/volume and A2H gain.
- `components/MappingDrawer.qml:26`, `:173` and `components/Modes.js:43` cover layered remaps, turbo and keyboard/mouse presets. `components/AxesDrawer.qml:42`, `:274` cover live stick response and synchronized trigger editing.

## Verification

```text
./ui/inir-plugin/check-qml.sh  → exit 0
PASS manifest + passive overlay contract + int property guard
PASS Qt syntax: 12 QML files
python3 ui/inir-plugin/check-ipc.py --mock target/debug/dualfusiond  → exit 0
PASS v1: 13 operations + speaker_test, modes, topics, test kinds, NDJSON framing
 DEBUG qml: PASS radial close + diagnostics teardown
./ui/inir-plugin/check-qml.sh --full-load  → exit 0
 DEBUG qml: PASS full Panel.qml + drawers + HUD + radial + compact
```

The full-load test (`check-qml.sh:60`) ran real Quickshell on nested niri under headless Weston with an isolated mock daemon. Only the host `qs/GlobalStates` singleton was stubbed. **0** lines matched `ERROR:|unavailable|Invalid property`. Quickshell selects its PanelWindow backend at runtime; only those declarations exempt the static uncreatable-type diagnostic. All other lint warnings fail the check. The standalone IPC run emitted a BreezeLight fallback warning and passed again without it under `QT_QPA_PLATFORMTHEME=generic`.

Additional temporary checks: 17 mock readback assertions passed, all 7 anchors and all slider targets were exercised, and 231 curve samples matched the prebuilt Rust `StickConfig::apply` (maximum absolute error 1.2717401765005576e-7). Inspected screenshots of the main and compact views, both mapping tabs, axes and overlays. Physical hardware and the live iNiR desktop were not tested.
