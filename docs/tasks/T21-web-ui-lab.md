# T21: DualFusion Spatial Web UI Design Studio (`ui/web-lab/`)

## Mission
Build a museum-grade, deeply interactive Web UI Design Studio in `ui/web-lab/` inside this `exp/ui-spatial-lab` worktree so the user can compare, test, and pick from **4 radically better spatial UI paradigms** for **NixOS (Niri + iNiR)** and **SteamOS (1280×800 Gaming Mode + Decky)** alongside a **5th Classic 422px 1:1 Baseline** tab.

**Core Constraint from User**:
> "在不改变原有设计风格的前提下，用网页进行设计... 做出几版能够优化100000倍的给我让我挑选"
- **100% preserve DualFusion's signature visual DNA**: matte-graphite dark surfaces (`#16181D`, `#1B1E26`, `#222630`, `#282D39`), whisper smoked borders (`rgba(255,255,255,0.08)`), **Warm Champagne Gold `#DDB898`** primary accent (`#1C1814` dark ink on filled champagne pills), overlapping **Tactile Jewel DualOrb Venn** hero, and the 5 signature jewel protocol colors (`Xbox #28C76F`, `Direct #2DD4BF` smoked ring+dot, `DS5/DSE #5B6EF5`, `Keyboard #D9822B`, `DS4 #E04F7B`).
- **Eliminate all cramping**: generous spatial breathing room, zero text overlap, zero truncated labels, zero generic emojis (use crisp inline SVG icons and geometric PS glyphs `△ ○ × □`), tabular monospace numbers (`tabular-nums`), and tactile spring transitions (`cubic-bezier(0.22, 1, 0.36, 1)`).

---

## Architecture & Directory Layout (`ui/web-lab/`)

Use clean, zero-bundler modern ES Modules + CSS Custom Properties + HTML5 Canvas2D / SVG + a pure Python 3 stdlib server (`server.py`) that also bridges live Unix socket RPC to `$XDG_RUNTIME_DIR/dualfusion.sock` when `dualfusiond` is running!

```text
ui/web-lab/
├── README.md
├── server.py                  # Stdlib HTTP server (127.0.0.1:18450) + /api/ping & /api/rpc -> dualfusion.sock
├── verify_studio.py           # Automated HTTP + headless Chrome layout/overflow/JS-error check
├── index.html                 # Top Studio Switcher Bar + Viewport Stage + Overlay Layer
├── styles/
│   ├── tokens.css             # Matte-graphite, champagne #DDB898, protocol jewel tokens, typography
│   └── studio.css             # Studio chrome, simulated Niri/SteamOS backdrops, transitions, cards
└── js/
    ├── main.js                # Router (?edition=...&stage=...&expanded=...&radial=...), keyboard/gamepad hooks
    ├── state.js               # Reactive store: Sandbox simulator + Live dualfusiond RPC sync + Zh/En i18n
    ├── gamepad.js             # Real browser WebGamepad API live reader + D-Pad/L1/R1 navigation driver
    ├── widgets/
    │   ├── dual-orb.js        # Canvas/SVG overlapping Venn DualOrb (battery arc, rolling glyph, ripple, wheel/click)
    │   ├── controller-svg.js  # Interactive DualSense / Edge (0DF2) vector blueprint with clickable hit-zones & live deflection
    │   ├── curves.js          # Interactive 2D Stick Curve Canvas, Adaptive Trigger Force-Travel Canvas, A2H Passband Canvas
    │   └── overlays.js        # In-game 5-sector Radial Wheel (Hold Mute) + Passive Status HUD toast
    └── editions/
        ├── wing.js            # Edition A: Morphing Dual-Wing Command Center (NixOS iNiR Top-Right 396px -> 980px)
        ├── anatomy.js         # Edition B: Spatial Controller Anatomy Studio (Point-and-Tune 1060x640 Blueprint Workbench)
        ├── steamos.js         # Edition C: SteamOS Dual-Stage Cockpit (Zero-Scroll 360x800 QAM + L1/R1 1280x800 Fullscreen Deck Studio)
        ├── bento.js           # Edition D: Niri Horizon Command Bar (860x54) + Zero-Nesting Asymmetric Bento Matrix (1120x600)
        └── classic.js         # Baseline: Classic 422px Single-Column Drawer Reference for instant A/B comparison
```

---

## Top Studio Comparison Bar (Non-Intrusive Top Chrome)
At the top of `index.html`, render a sleek, compact Studio Control Bar (`52px` height, visually distinct from the simulated OS stage below) allowing 1-click switching and testing:
1. **Edition Switcher Pills**:
   - `方案 A · 双翼展开舱 (NixOS)` (`?edition=wing`)
   - `方案 B · 手柄解剖台 (直觉点选)` (`?edition=anatomy`)
   - `方案 C · SteamOS 双态舱 (掌机 QAM+全屏)` (`?edition=steamos`)
   - `方案 D · Niri 天际栏+Bento` (`?edition=bento`)
   - `对照 · 原版 422px 基线` (`?edition=classic`)
2. **Live Simulator / Hardware Controls**:
   - **数据源**: `沙盒模拟` <-> `连接真守护进程 (Live IPC)` (auto-detects `/api/ping` + indicates if a physical controller is active via browser WebGamepad API!)
   - **模拟连接**: `USB 1000Hz` / `BT 0x36 满血` / `未连接`
   - **物理型号**: `DualSense` / `DualSense Edge`
   - **呼出游戏轮盘 (`Space` / 长按静音)** button -> toggles the passive 5-sector Radial Wheel overlay!
   - **中 / EN** language toggle!

---

## Detailed Specification of the 4 Candidate Editions

### Edition A (`wing.js`): 「双翼展开中枢」(Morphing Command Wing — NixOS iNiR 进化版)
- **Backdrop**: Simulated Niri scrolling-tiling desktop (`kitty` + game window tiles subtly dimmed behind top-right anchored overlay).
- **Why it beats the original**:
  - **Collapsed Quick Mode (`396px` width, default `?edition=wing&expanded=0`)**:
    - Clean, uncrowded daily flyout:
      - Header: `● 全局默认 ▾` quick profile popover + `自动/手动` pill + Compact/Pause/Close SVG buttons.
      - Hero: Spacious **DualOrb Venn** + clean horizontal 5-jewel protocol selector strip underneath (no cramped overlapping side arc!).
      - Hardware strip: `USB · 1000 Hz (p99 1.04ms)` pill (clickable 1-click 1000Hz toggle) + `已隐藏 / 隐藏待命` tactile champagne pill.
      - Two clean, full-width tactile sliders: `震动强度` + `扬声器 (Auto 跟随系统)` + Mic target quick chip (`手柄麦 / 系统麦`).
      - **Left Edge Vertical Icon Rail (6 crisp SVG tabs)**: `映射与背键` / `摇杆与曲线` / `扳机阻尼` / `触觉与蓝牙4ch` / `游戏方案` / `硬件诊断`.
  - **Expanded Dual-Wing Mode (`980px` width, `?edition=wing&expanded=1&tab=triggers|sticks|mapping|audio|profiles|diag`)**:
    - Clicking any icon on the Left Rail smoothly expands a **`584px` spacious 2-column Left Workspace Wing** while **keeping the `396px` DualOrb Quick Wing pinned on the right**!
    - Zero `"← 返回主面板"` back-and-forth! You can switch protocols, toggle Hide Physical, or adjust Rumble on the right while tuning **side-by-side L2 + R2 interactive force curves**, **side-by-side Left + Right stick curves + Flick Stick**, **spacious 2-column Button/HybridKey/Chord/Edge `0DF2` mapping**, or **interactive A2H frequency passband DSP** on the left!

### Edition B (`anatomy.js`): 「手柄解剖直觉台」(Spatial Anatomy Studio)
- **Backdrop**: Precision dark studio canvas (`1080px × 650px` centered floating workbench — usable as both a NixOS `Mod+Shift+D` Studio Window and SteamOS Fullscreen Tuner).
- **Left Pane (`580px`)**:
  - Compact top bar with mini DualOrb Venn pill, 5-jewel protocol selector, active profile chip, `伪装 Edge (0DF2)` quick badge, and `[正面解剖 / 背键与肩键视角]` toggle.
  - Large, high-craft **interactive SVG DualSense / Edge Blueprint**:
    - Hovering or clicking any physical component highlights it with warm champagne `#DDB898` callout lines and live telemetry readout (`L2 0%`, `LX/LY`, `Touch x=960 split`, `Paddle L/R`, `4ch Voice Coils`).
    - Supports interactive mouse test (drag sticks / pull triggers / click buttons right on the SVG!) AND live physical WebGamepad input!
- **Right Pane (`480px`) — Context-Morphing Spatial Inspector (`?edition=anatomy&zone=triggers|sticks|touchpad|buttons|paddles|audio`)**:
  - Clicking **L2 / R2** -> Interactive Adaptive Trigger Force-Travel Graph (`Off / Feedback / Weapon 0x25 / Bow 0x22 / Vibration`), L2↔R2 Sync, `覆盖原生扳机`, Hair + Rapid Trigger sliders, and `[测试扳机脉冲]`.
  - Clicking **Left / Right Stick** -> Interactive 2D Response Curve Canvas (`Linear / Precision / Dynamic / Aggressive / Custom Exponent`), Deadzone & Anti-Deadzone sliders, Swap Sticks, and Gyro / Flick Stick activation.
  - Clicking **Touchpad** -> Visual Touchpad Split-Click (`x=960` left/right binding targets), 4-Way Swipe directional action pickers (`上/下/左/右`), and `原生 / 鼠标触控 / 旋钮滚轮` mode switcher.
  - Clicking **Face / D-Pad / Bumpers** -> Clean 3-Layer (`常规 / 组合 / 长按`) + `HybridKey 跨模式快捷键` + independent `Turbo Hz` + 6-slot `双键和弦 (Chords)` editor.
  - Clicking **Edge Back Paddles & Fn (`Fn L/R, 背键 L/R`)** -> Prominent **`伪装为 DualSense Edge (054c:0df2)`** master switch + direct native Edge paddle & Fn target/source mapper!
  - Clicking **Speaker / Center / Mic** -> PipeWire 4ch Sink + interactive A2H Bandpass (`25–300 Hz`) DSP graph + BT `0x36` Opus Speaker/Headset route + Mic mute target.

### Edition C (`steamos.js`): 「SteamOS 双态原生掌机舱」(1280×800 QAM + Fullscreen Gamepad Deck)
- **Viewport**: Framed inside an authentic **`1280×800` (16:10 Steam Deck OLED)** display container so proportions are 100% realistic!
- **Sub-mode C1 — Zero-Scroll `360×800` Right-Side QAM Drawer (`?edition=steamos&stage=qam`)**:
  - Anchored to the right edge of the `1280×800` game screen, leaving the left `920px` game view visible.
  - **100% ZERO vertical scrollbar**: carefully budgeted vertical rhythm (`padding: 16px`, `gap: 10px`) fitting all mid-game essentials on one screen:
    1. Compact DualOrb + Battery + Transport/Hz header (`DualSense · BT 0x36 · 86% · 800 Hz`)
    2. Active Steam Game Profile badge (`Steam · Cyberpunk 2077 · 自动匹配`)
    3. 5-Jewel Protocol Grid (`Xbox` / `直连` / `DS5` / `键鼠` / `DS4`, large `46px` touch/D-pad pills)
    4. Two gamepad-friendly horizontal sliders (`震动 100%`, `扬声器 Auto`)
    5. 2×2 Quick Hardware Matrix: `隐藏物理 [已隐藏]` · `USB 1000Hz [开启]` · `伪装 Edge [0DF2]` · `桌面触觉 [A2H]`
    6. Primary Champagne Action Button at bottom: **`[□ / 点击] 打开全屏手柄调校舱 (1280×800)`**
- **Sub-mode C2 — `1280×800` Fullscreen Gamepad Studio (`?edition=steamos&stage=studio&tab=0..4`)**:
  - Fills the `1280×800` Deck screen with an airy console-grade interface navigable by **Mouse, Keyboard (`Q`/`E` for `L1`/`R1`, Arrow keys, `Enter`, `Backspace`/`Esc`), AND real DualSense via WebGamepad API**!
  - Top Bumper Bar: `[L1]  01 概览与方案  ·  02 自适应扳机  ·  03 摇杆与体感  ·  04 映射与背键  ·  05 蓝牙4ch与诊断  [R1]`
  - Spacious 2-column 16:10 content area with large readable typography (`15px–18px`), live curve graphs, and tactile focus ring (`2px solid #DDB898`).
  - Bottom SteamOS Legend Strip: `× 确认/切换   ○ 返回快捷栏   □ 硬件自检脉冲   △ 保存为当前游戏方案`.

### Edition D (`bento.js`): 「Niri 战术天际栏 + Bento 矩阵」(Horizon Dock & Zero-Nesting Bento)
- **Why Niri tiling users will love it**:
  - **Top Horizon Command Bar (`880px × 54px`, `?edition=bento&expanded=0` or `1`)**:
    - Sleek floating horizontal bar at top-center: Mini DualOrb Venn emblem + inline 5-jewel protocol pills + `● 全局默认 ▾ (自动)` + live `USB 1000 Hz · p99 1.0ms` + `已隐藏` + `[矩阵面板 ▾]`.
  - **Asymmetric 5-Card Bento Matrix (`1120px × 600px`, `?edition=bento&expanded=1`)**:
    - **Zero nested drawers!** All 5 subsystems visible simultaneously in a balanced CSS Grid:
      - **Area 1 (Top-Left, DualOrb & Identity)**: Live DualOrb Venn, Hide Physical (with hot-rebind status), 1-click 1000Hz toggle, `0DF2` Edge Persona toggle, Rumble & Speaker sliders.
      - **Area 2 (Top-Center, Adaptive Triggers)**: Interactive L2/R2 Force-Travel Curve + `Off / Feedback / Weapon / Bow / Vibration` pills + `覆盖原生扳机`.
      - **Area 3 (Top-Right, Sticks & Gyro)**: Interactive Stick Response Curve + Deadzone ring + `Flick Stick / 鼠标体感` quick matrix.
      - **Area 4 (Bottom-Left, PipeWire 4ch & A2H DSP)**: Live A2H `25–300 Hz` passband visualizer + Gain/Threshold + BT `0x36` Opus Speaker/Headset + Mic target.
      - **Area 5 (Bottom-Right, Quick Mapping, Chords & Telemetry)**: Layer/HybridKey/Split-Click/Edge Paddle quick-bindings + Niri/Steam foreground rule + `p50/p95/p99` polling histogram bars.

### Baseline Tab (`classic.js`): 「原版 422px 单列对照基线」
- Renders a faithful `422px` right-anchored single-column flyout (with the stacked 6-drawer navigation tunnel) using the exact same state store, plus a subtle side callout note highlighting the spatial & ergonomic differences vs Editions A–D so the user can A/B test directly!

---

## Automated Verification Requirements
1. **`python3 -m py_compile ui/web-lab/server.py ui/web-lab/verify_studio.py`** passes cleanly.
2. **`ui/web-lab/verify_studio.py`** must:
   - Start `server.py` on an ephemeral localhost port, test `/api/ping` and static asset serving (`200 OK` for all `.html`, `.css`, `.js` modules).
   - Run headless `google-chrome --headless=new` (or `--dump-dom` / CDP check / screenshot capture) across:
     - `?edition=wing&expanded=0`
     - `?edition=wing&expanded=1&tab=triggers`
     - `?edition=wing&expanded=1&tab=mapping`
     - `?edition=anatomy&zone=triggers`
     - `?edition=anatomy&zone=paddles`
     - `?edition=steamos&stage=qam`
     - `?edition=steamos&stage=studio&tab=1`
     - `?edition=bento&expanded=1`
     - `?edition=classic`
     - `?edition=wing&radial=1`
   - Assert **zero uncaught JS errors**, **zero broken module imports**, and verify **zero unintended horizontal overflow** (and zero vertical scrollbar inside SteamOS `360x800` QAM drawer!).
3. Write a concise summary of all 4 editions, architecture, and verification results to `docs/tasks/T21-report.md`.
