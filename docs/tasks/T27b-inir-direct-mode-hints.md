# T27b: NixOS iNiR Plugin — Clear Direct-Mode Hints & Quick Switch to Virtual DS5

## Goal
During real DualSense hardware testing, users in USB `Direct` (`原生直连`) mode opened `高级手感` / `摇杆曲线` / `按键映射` and were confused why settings that require virtual controller interception (stick curves, button remapping, gyro, touchpad mouse/dial, Edge `0DF2`) didn't take effect in `Direct` mode (whereas lightbar color and manual adaptive triggers now work directly in `Direct` mode via T27a).

Add a sleek, compact, 1-line warm-champagne notice banner with a 1-click **"切至虚拟 DS5"** button to `FeelDrawer.qml`, `AxesDrawer.qml`, and `MappingDrawer.qml` whenever `service.snapshot?.effective_mode === "direct"`.

## Owned Files (and Boundaries)
- **ONLY edit files inside `ui/inir-plugin/`** (and write report to `docs/tasks/T27b-report.md`).
- **DO NOT touch** `crates/`, `packaging/`, `nix/`, `ui/steamos-decky/`, or `/etc/nixos/`.
- Keep code clean, direct, and non-defensive.

## Requirements
1. Create a tiny reusable component `ui/inir-plugin/components/DirectHint.qml` (or clean inline component) styled to match DualFusion's matte-graphite + warm champagne (`ipc.accentColor`) aesthetic:
   - `visible: (service.snapshot?.effective_mode ?? "direct") === "direct"`
   - Compact single-row dark champagne-tinted rounded card (`radius: 10`, `border.width: 1`, integer `font.pixelSize` — NO float literals on int properties!)
   - Text explaining clearly:
     - `FeelDrawer.qml`: `t("当前为原生直连：灯条与手动扳机直接生效；触控板/体感/Edge 需切至虚拟模式", "Direct mode: lightbar & manual triggers apply directly; touchpad, gyro & Edge require a virtual mode")`
     - `AxesDrawer.qml`: `t("当前为原生直连：摇杆曲线与死区仅在虚拟模式下生效", "Direct mode: stick curves & deadzones require a virtual mode")`
     - `MappingDrawer.qml`: `t("当前为原生直连：按键映射、背键与和弦仅在虚拟模式下生效", "Direct mode: button remaps, paddles & chords require a virtual mode")`
   - Compact champagne action `Pill` button: `t("切至虚拟 DS5", "Switch to DS5")` → calls `service.mode("virtual_ds5")`.
2. Ensure `check-qml.sh --full-load` tab geometry checks (`checkTab(page)`) remain 100% happy when `DirectHint` is visible or hidden!
3. Also verify `KeystonePeek.qml` USB overclock button text remains crisp when `pollInfo` reports `1000 Hz` or `oc_module_loaded`.

## Verification Commands (MUST ALL PASS)
Run inside `/home/xy/projects/dualfusion-linux`:
1. `ui/inir-plugin/check-qml.sh --full-load` (0 warnings, 0 errors!)
2. `python3 ui/inir-plugin/check-ipc.py --mock` (100% pass!)

Write a concise summary to `docs/tasks/T27b-report.md`.
