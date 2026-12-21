# Task T05: NixOS Flagship — Native iNiR Plugin (`ui/inir-plugin/`)

## Objective

Build the native **iNiR (`qs-rs` / Quickshell QML)** plugin in `ui/inir-plugin/` matching the host's iNiR architecture (reference plugin pattern: `/etc/nixos/modules/home/inir/plugins/asus-hardware/plugin.json` and `Panel.qml`, without modifying `/etc/nixos`), delivering the full **DualFusion Tactile Jewel + GPU Iris Motion + Non-Focusable Overlay Radial Wheel** experience on Niri + iNiR.

## Owned Files

- `ui/inir-plugin/**`
- `docs/tasks/T05-report.md`

Do NOT modify Rust crates or `/etc/nixos`.

## Technical Requirements

### 1. Plugin Manifest (`ui/inir-plugin/plugin.json`)
- Compatible with iNiR component plugin discovery:
  - `id: "dualfusion"`, `kind: "component"`, `provides: "modules/dualfusion"`, `parts: { "panel": "Panel.qml" }`, `permissions: ["process", "socket"]` (or `["process"]` using `Quickshell.Io.Socket` / `dualfusionctl` bridge cleanly!).
- Provide a clean `DualFusionService.qml` singleton/component that connects directly to `$XDG_RUNTIME_DIR/dualfusion.sock` (via `Quickshell.Io.Socket` or lightweight `Process` running `dualfusionctl watch --json` with auto-reconnect, zero polling!) so state updates and radial open/close events arrive in `<2ms`.

### 2. Tactile Jewel Dual-Orb Flyout (`Panel.qml`, `components/DualOrb.qml`, `components/ProtocolArc.qml`)
- **Visual Language** (exact palette from `docs/PROTOCOL.md` + iNiR Material/frosted aesthetic):
  - **Left Input Orb**: Cobalt Blue (`#2563EB`) for DualSense, Orchid Purple (`#9333EA`) for Edge, Slate hollow ring when waiting. Outer animated battery arc + crisp percentage badge; clicking flips/opens the **Hardware Test & Latency Histogram** drawer.
  - **Right Output Orb**: Enamel color + crisp white symbol per protocol (`Xbox` `#10B981`/`A`, `Direct` `#38BDF8` hollow ring + center dot/`◎`, `DS5` `#6366F1`/`△`, `Keyboard` `#F59E0B`/`K`, `DS4` `#F43F5E`/`○`).
  - **GPU-Accelerated Motion**:
    - Iris/aperture expand & contract transition on mode switch (QML `NumberAnimation` + custom `Canvas`/ShaderEffect iris mask).
    - Dual-glyph vertical roll animation when scrolling wheel over output orb.
    - Hover reveals a **curved 5-mode protocol arc** (`ProtocolArc.qml`) for single-click instant mode switch.
    - Pause splits both orbs diagonally (`±6px`) and desaturates to Slate (`#64748B`).
    - Rumble pulse ripple radiating outward from the orb during vibration/haptics tests.
- **Quick Controls in Flyout**:
  - Wired / BT badge + measured polling rate chip (`USB · 1000 Hz ⚡` or `BT · 250 Hz`, showing p50/p99 μs on hover).
  - Rumble intensity slider, Audio-to-Haptics toggle + gain slider, Hide Physical (Linux HidHide) toggle, Hardware Mute sync button + orange LED indicator.
  - Active foreground app chip (e.g. `Niri · steam_app_2215430`) + one-click **Save Profile for Foreground**.

### 3. Non-Focusable In-Game Precision 5-Sector Radial Wheel (`components/RadialOverlay.qml`)
- Separate `PanelWindow` bound to `WlrLayer.Overlay`, `WlrKeyboardFocus.None`, `exclusionMode: ExclusionMode.Ignore`, `mask: Region {}` (click-through, NEVER steals focus from fullscreen games!).
- Supports 7-position screen anchoring (`TopLeft`, `TopCenter`, `TopRight`, `Center`, `BottomLeft`, `BottomCenter`, `BottomRight`).
- Driven live by `radial` IPC events from `dualfusiond`:
  - **Center-Right**: 5-sector precision ring (`Xbox A`, `Direct ◎`, `DS5 △`, `Keyboard K`, `DS4 ○`) with highlighted sector radial pop-out (`+10px`) and inner directional color arc.
  - **Left Vertical Slider**: Smooth GPU-animated bar for Rumble / Speaker Volume / Audio-to-Haptics gain (driven by left stick Y).
  - **Right Action Cluster**: `R1` Remap · `△` Pause · `□` Hide Physical · `×` Save Game Profile · `○` Close.
  - **Bottom Bar**: Colored battery icon + percentage + transport indicator.

### 4. Hardware Diagnostics & Profile Settings Drawer (`components/DiagnosticsDrawer.qml`, `components/SettingsDrawer.qml`)
- Live stick circularity visualizer (left & right stick real-time dots + deadzone circles), L2/R2 analog bars, 2-finger touchpad live canvas, 6-axis gyro readout, polling rate microsecond histogram bar chart, and Bluetooth `0x31`/`0x32`/`0x36`/`0xD4` debug counters + one-click test buttons (`Haptics L/R/Both`, `Speaker Chime`, `Trigger Pulse`).
- Compact non-scrolling tabbed settings (General, Sticks & Triggers, Touchpad & Gyro, Audio & BT, Profiles).

## Verification Commands

- Validate `plugin.json` is valid JSON (`python3 -m json.tool ui/inir-plugin/plugin.json`).
- Validate QML syntax on all `.qml` files (using `qmllint` if available in Nix/system, plus a headless QML parse check or static structural validator script in `ui/inir-plugin/check-qml.sh`).
- Verify `DualFusionService.qml` parses real NDJSON frames emitted by `dualfusiond --mock` (write a small verification script testing IPC JSON contract compatibility).
- Write concise report to `docs/tasks/T05-report.md`.
