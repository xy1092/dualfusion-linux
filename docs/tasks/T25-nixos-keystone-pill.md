# T25: NixOS iNiR Plugin — Keystone DualOrb Morphing Pill + Cohesive Radial Compass

## Goal
Upgrade the production NixOS iNiR Quickshell plugin (`ui/inir-plugin/`) from the classic 422px single-drawer flyout to the finalized **Keystone DualOrb Morphing Pill + Cohesive Central Radial Compass** design prototyped and approved in `exp/ui-spatial-lab` (`ui/web-lab/js/editions/keystone_pill.js`, `ui/web-lab/js/widgets/overlays.js`, `ui/web-lab/styles/instruments.css`).

**Reference Implementation (read-only inspiration — do NOT edit files in `dualfusion-ui-lab`):**
- `/home/xy/projects/dualfusion-ui-lab/ui/web-lab/js/editions/keystone_pill.js`
- `/home/xy/projects/dualfusion-ui-lab/ui/web-lab/js/widgets/overlays.js`
- `/home/xy/projects/dualfusion-ui-lab/ui/web-lab/styles/instruments.css` (lines 205-360)
- User's own clavis Keystone surface for motion feel: `/home/xy/.config/quickshell/clavis/Modules/Keystone/Styles/Shared/KeystoneSurface.qml`

## Owned Files (and Boundaries)
- **ONLY edit files inside `ui/inir-plugin/`** (and write completion summary to `docs/tasks/T25-report.md`).
- **DO NOT touch** `crates/`, `ui/steamos-decky/`, `packaging/`, `nix/`, or `/etc/nixos/`.
- Keep code clean, direct, and non-defensive.

## Hard Host & Verification Contracts (MUST NOT BREAK)
1. `ui/inir-plugin/plugin.json` MUST remain unchanged (`id: "dualfusion"`, `kind: "component"`, `provides: "modules/dualfusion"`, `parts: {"panel": "Panel.qml"}`, `permissions: ["process"]`).
2. `Panel.qml` MUST remain a `Scope` exposing:
   - `property bool open`
   - `property bool alive`
   - `property var screen`
   - `property string drawer`
   - `readonly property alias service: ipc`
   - `readonly property var pages` & `readonly property var currentPage`
   - `function show(): void`, `function hide(): void`, `function toggle(): void`, `function toggleDrawer(name: string): void`
3. **`check-qml.sh --full-load` compatibility**:
   - `check-qml.sh` runs `qmlformat`, `qmllint --max-warnings 0`, int-property float-literal guard (`font.pixelSize` / `border.width` must NEVER have float literals like `1.5`), and a real Wayland `quickshell` `--full-load` harness that opens `Panel { open: true }`, sets `panel.drawer = "mapping" | "axes" | "feel" | "profiles" | "diagnostics" | "settings"`, checks `panel.currentPage?.item?.visible`, `checkTab(page)`, and `checkLog(page)`!
   - Therefore, setting `root.open = true` MUST show the `hub` state, and setting `root.drawer = "<name>"` MUST switch the Hub to the tab containing that drawer and make `currentPage.item.visible === true` with valid Flickable tab geometry!
4. **Passive Overlay Contract** (`components/RadialOverlay.qml` & `components/StatusHud.qml`):
   - MUST keep verbatim:
     - `WlrLayershell.layer: WlrLayer.Overlay`
     - `WlrLayershell.keyboardFocus: WlrKeyboardFocus.None`
     - `exclusionMode: ExclusionMode.Ignore`
     - `mask: Region {}`

## Functional & Visual Requirements

### 1. Keystone DualOrb Morphing Pill (`Panel.qml` + modular `components/CompactBadge.qml` / `components/KeystonePeek.qml` as appropriate)
A single persistent `PanelWindow` (`id: pillWindow`, `WlrLayershell.layer: WlrLayer.Overlay`, `WlrLayershell.namespace: "inir:dualfusion-pill"`, `exclusionMode: ExclusionMode.Ignore`, `color: "transparent"`) anchored to `pillEdge` (`"top-right"` default, plus `"top"`, `"bottom"`, `"left"`, `"right"`):

- **4 States (`pillState`: `"rest" | "peek" | "hub" | "toast"`)**:
  1. **`rest`（静息双球）**:
     - Horizontal edges (`top-right`, `top`, `bottom`): `108 × 48` pill (`radius: 24`), matte graphite `#E8181A21` + subtle `#1FFFFFFF` border.
     - Vertical side edges (`left`, `right`): `58 × 96` vertical pill (`radius: 24`) with Compact DualOrb rotated cleanly vertically (battery ring orb on top, protocol jewel orb on bottom, glyph upright).
     - Hovering enters a subtle `90ms` champagne-gold breathing highlight (`border.color: ipc.accentColor`) then smoothly expands into `peek` (`500ms` elastic/OutBack). Clicking opens `peek`; right-clicking triggers a radial compass preview/toggle (`ipc.control("radial_toggle")` or opens hub mapping).
     - When `pillState === "rest"` or `"toast"`, `WlrLayershell.keyboardFocus: WlrKeyboardFocus.None` so it never steals game/desktop keyboard focus! When `pillState === "hub"`, allow `WlrKeyboardFocus.OnDemand` for text inputs/shortcuts.
  2. **`peek`（悬停快控 — Orientation-Aware!）**:
     - **Horizontal edges (`top-right`, `top`, `bottom`)**: **`476 × 276`** balanced centered-hero squircle (`radius: 24`):
       - Top row (3 symmetric columns: `126px | fill | 126px`):
         - Left: Profile badge pill (`全局默认` / foreground app) + `USB · 1000 Hz` polling badge (click calls `ipc.control("poll_info")` or opens diagnostics).
         - Center: Full `DualOrb` (scaled cleanly `~0.84`) + `DualSense → 原生直连` caption.
         - Right: `隐藏物理 / 隐藏待命` toggle pill + warm champagne primary button `展开大舱 ↘` (transitions to `hub`).
       - Middle row: Full-width **5 Protocol Jewel pills** (`Xbox / 直连 / DS5 / 键鼠 / DS4`, clicking switches mode via `ipc.setMode(...)`).
       - Sliders row: Side-by-side **震动强度** & **扬声器** (`Level` / sleek horizontal sliders with mute/auto toggle).
       - Bottom row: 2 equal-width quick toggles — **`Edge · 0DF2`** (`edge_persona`) and **`A2H 触觉`** (`a2h_enabled`).
     - **Vertical side edges (`left`, `right`)**: **`276 × 456`** portrait blade (`radius: 24`):
       - Vertically stacked along the side edge (no awkward horizontal protrusion!):
       - Top: Centered `DualOrb` + caption
       - Row 2: Profile + `USB · 1000 Hz` side-by-side
       - Row 3: 3-over-2 grid of the 5 Protocol Jewels (`Xbox / 直连 / DS5` on top row, `键鼠 / DS4` on bottom row)
       - Row 4: Full-width stacked `震动强度` & `扬声器` sliders
       - Row 5: `Edge · 0DF2` + `A2H 触觉`
       - Row 6: `隐藏物理` + `展开大舱 ↘`
     - Pointer leave from `peek` waits `260ms` grace period before collapsing to `rest` (`360ms` OutCubic). Never collapse while dragging a slider or when `pillPinned` is true!
  3. **`hub`（展开大舱 `920 × 616`）**:
     - Smoothly expands on `展开大舱 ↘`, `Super+D` (`root.toggle()` / `root.open = true`), or `onQuickRemapRequested`.
     - Top nav bar (`56px`): Compact DualOrb badge + 6 clean horizontal tabs matching all real pages (`概览`, `映射与背键`, `摇杆曲线`, `高级手感`, `游戏方案`, `诊断`, `设置` — or 5/6 clean tabs where every one of `pages` (`mapping`, `axes`, `feel`, `profiles`, `diagnostics`, `settings`) is directly accessible and maps 1:1 with `root.drawer`!).
       - Note on `root.drawer` & `check-qml.sh --full-load`:
         - When `root.drawer === ""` in `hub`, show the spacious **Overview** split view (Left: DualOrb + 5 Protocol Jewels + `UsbPolling` + Hide Physical + Rumble/Speaker + Quick Toggles; Right: `ProfilesDrawer` or live status summary).
         - When `root.drawer` is one of `"mapping" | "axes" | "feel" | "profiles" | "diagnostics" | "settings"`, show a clean 2-column Hub (or compact Left live DualOrb + protocol rail `270px` + Right spacious drawer workspace `fillWidth` hosting the exact `currentPage.item` Flickable!). That guarantees ALL 6 drawers have generous room (way wider than old 422px!), `currentPage.item.visible` is true, and `checkTab(page)` geometry checks pass cleanly!
     - Top-right controls in Hub: `固定 (Pin)` toggle button (`pillPinned`) + `收起 (×)` button (`root.open = false; pillState = "rest"`).
     - `Esc` key collapses `hub` back to `rest` (unless pinned? No, `Esc` always closes `hub` and sets `root.open = false`).
  4. **`toast`（瞬态通知 `320 × 56`, `radius: 28`）**:
     - Whenever `ipc.snapshot.effective_mode` changes, mic mute changes, or foreground profile switches while pill is in `rest` (or right after `RadialOverlay` closes with a mode change!), morph into `320 × 56` toast showing compact DualOrb + status text (e.g., `虚拟 DS5 · 1000 Hz` or `麦克风已静音`) + subtle animated champagne VU bars, then auto-shrink back to `rest` after `2000ms`.

### 2. Cohesive Central Radial Compass (`components/RadialOverlay.qml`) ↔ Edge Pill Choreography
- Upgrade `RadialOverlay.qml` visually to match the Keystone aesthetic:
  - Remove heavy boxy outer border; render a clean, airy 3-part floating HUD:
    - Left: Frosted matte-graphite vertical pill (`#E6181A21`, `radius: 20`) with champagne vertical Rumble/Speaker/A2H bar + percentage.
    - Center: Frosted matte-graphite 5-sector annular ring (`#EB181A21`) with fine champagne outer hairline (`#40DDB898`), glowing jewel-tinted highlighted sector, crisp glyph + short label per sector, and a centered frosted circular hub containing a **live mini DualOrb** (mirroring `focusMode` color & glyph!) + protocol title + subtle hint.
    - Right: Frosted matte-graphite vertical pill (`#E6181A21`, `radius: 20`) with crisp keycap badges (`R1 映射`, `△ 暂停/继续`, `□ 隐藏物理`, `× 保存配置`, `○ 关闭`).
- **Live Edge Pill Choreography**:
  - While `ipc.radial?.open === true`:
    - The resting edge pill (`pillWindow`) enters `compassLink` state: border glows in `Modes.find(focusMode).color` and its compact DualOrb badge live-mirrors `ipc.radial.highlighted_sector`!
  - When `ipc.radial?.open` transitions from `true` → `false` and `effective_mode` changed:
    - Edge pill automatically pops into `toast` (`320 × 56`) confirming the new mode & Hz, then returns to `rest`!

### 3. Settings Integration (`components/SettingsDrawer.qml`)
- In the Appearance (`外观`) tab of `SettingsDrawer.qml`, add a clean **药丸停靠位置（Pill Edge）** selector (`右上 / 顶中 / 底中 / 左中 / 右中`) and **悬停快控开关（Hover Peek）** toggle, bound to `Panel.qml` (`pillEdge`, `hoverPeekEnabled`) and persisted cleanly via a tiny local settings file or `Settings` / `Process` (or simple `FileView` in Quickshell.Io if available, without breaking `dualfusiond` `AppSettings` schema!).

## Verification Commands (MUST ALL PASS)
Run inside `/home/xy/projects/dualfusion-linux`:
1. `ui/inir-plugin/check-qml.sh --full-load` (must pass with 0 warnings and 0 errors!)
2. `python3 ui/inir-plugin/check-ipc.py --mock` (must pass 100%!)

Write a concise summary of changed files and exact verification results to `docs/tasks/T25-report.md`.
