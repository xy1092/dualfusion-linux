# T22: Wave 2 Spatial Paradigms — Editions E, F, G, H (Bringing Studio to 8 Candidate Editions + Classic Baseline)

## Context
Build **4 additional, radically distinct interactive editions** (`orbital.js`, `console.js`, `arc_dock.js`, `palette_ide.js`) on top of the shared `ui/web-lab/` state store (`js/state.js`), design tokens (`styles/tokens.css`), and widgets (`js/widgets/{dual-orb,controller-svg,curves,overlays}.js`), and register them in the Top Studio Switcher Bar (`index.html` / `js/main.js`) and `verify_studio.py`!

Every edition MUST keep DualFusion's exact visual DNA:
- Matte-graphite dark surfaces (`#16181D`, `#1B1E26`, `#222630`, `#282D39`)
- Whisper hairline borders (`rgba(255,255,255,0.08)`)
- **Warm Champagne Gold `#DDB898`** primary accent (`#1C1814` ink on filled champagne pills)
- Signature **Tactile Jewel DualOrb** & 5 protocol jewel colors (`Xbox #28C76F`, `Direct #2DD4BF`, `DS5/DSE #5B6EF5`, `Keyboard #D9822B`, `DS4 #E04F7B`)
- **Zero emojis**, crisp inline SVG icons & PS glyphs (`△ ○ × □`), `tabular-nums`, generous spatial breathing room, zero overlap/truncation, full `中 / EN` support!

## Boldness Directive from User ("可以大胆一点"!)
Do NOT settle for polite "cards with sliders"! Make Editions E, F, G, H **daring, kinetic, physical-feeling instruments** while keeping DualFusion's matte-graphite + warm champagne `#DDB898` + Tactile Jewel palette:
1. **Horological Watchmaker Orbital Movement (Edition E `orbital.js`)**:
   - Center DualOrb becomes a precision **mechanical watchmaker dial** (`340px`) with rotating champagne degree bezel, live harmonic Audio-to-Haptics radial waveform rippling around the Input Orb, and 5 orbital jewel satellites that physically orbit/snap into the active 3-o'clock engagement dock with spring physics!
2. **Exploded 3-Plane Signal Pipeline + Mastering Rack (Edition F `console.js`)**:
   - Include a bold **"3D 信号流分层透视 / 机架切换" (Pipeline X-Ray Strip)** at the top of the 5-strip rack showing live animated champagne signal particles flowing across **Plane 1 (`Physical HID / 1000Hz`) → Plane 2 (`Curves · Chords · A2H DSP`) → Plane 3 (`47B OutputArbiter & Virtual 0DF2 / PipeWire 4ch`)**, paired with 5 vertical mastering fader strips, segmented VU peak meters, and **tactile resistance-snap trigger faders** (dragging the test pull handle across a `Weapon 0x25` or `Bow 0x22` zone visually compresses tension springs and snaps past the break-point!).
3. **Playable Diegetic Aim & Trigger Range + SteamOS Tactical Bottom Arc (Edition G `arc_dock.js`)**:
   - In the top 66% of the `1280×800` SteamOS viewport, build an actual **interactive Aiming, Flick-Stick & Trigger Firing Sandbox Canvas** (moving mouse or real WebGamepad moves the reticle through the active Stick Response Curve & Deadzone; clicking or pulling R2 fires targets with visual trigger-wall travel trace!), while the floating bottom **Curved Tactical HUD Dock** (`1220×244`) lets you tune curves/triggers and feel the difference in the firing range immediately!
4. **Niri Keyboard Command Matrix + Live 47-Byte HID Bitfield Inspector (Edition H `palette_ide.js`)**:
   - Bold keyboard-first `Mod+D` command palette (`1–5`, `/`, fuzzy instant-exec commands) + a live **47-Byte `OutputState47` / `0x36` Packet Matrix Visualizer** in the right telemetry pane where modified bytes (`[0..1]` flags, `[2..3]` motors, `[10..20]` R2 block, `[21..31]` L2 block, `[39..47]` Mic/Lightbar RGB) light up in warm champagne `#DDB898` with exact hex readouts in real time as you tweak any parameter!

---

## The 4 New Candidate Editions

### Edition E (`js/editions/orbital.js`, `?edition=orbital&satellite=triggers|sticks|mapping|audio`): 「同心星环无界舱」(Orbital DualOrb Studio)
- **Core Spatial Concept**: Elevate DualFusion's iconic **Overlapping DualOrb Venn** from a header widget into the **living circular centerpiece** of the entire UI!
- **Layout (`1080px × 660px` open radial canvas over dimmed Niri/SteamOS stage)**:
  - **Center Core (`320px × 320px` Concentric Instrument Dial)**:
    - Enlarged, ultra-crisp **DualOrb Venn** at the center surrounded by precision matte-graphite concentric rings, 270° champagne tick marks, and an orbital 5-Jewel Protocol Ring (`Xbox` / `Direct` / `DS5·Edge` / `KB` / `DS4`) that rotates/pulses smoothly when selected.
    - Clicking the Left Input Orb cycles/expands hardware link pills (`USB 1000Hz` overclock, `已隐藏` isolation, `0DF2` Edge persona); clicking/scrolling the Right Output Orb switches output protocols.
  - **4 Magnetic Satellite Pods** arranged asymmetrically at the 4 corners around the orbital core (connected by subtle champagne/slate Hairline leader arcs, clicking any pod expands/highlights its interactive curve or quick-controls):
    1. **Top-Left Pod — `L2 / R2 自适应扳机星舱`**: Live mini Force-Travel curve + 1-click `Off / Feedback / Weapon / Bow / Vibration` pills + `覆盖原生` toggle.
    2. **Top-Right Pod — `摇杆与 Flick Stick 星舱`**: Live Dual-Stick curve & deadzone ring + `Linear / Precision / Dynamic / Custom` + Gyro `Flick Stick / Mouse` pills.
    3. **Bottom-Left Pod — `PipeWire 4ch & A2H 频谱星舱`**: Live `25–300 Hz` voice-coil passband meter + Rumble & Auto-Speaker sliders + Mic target.
    4. **Bottom-Right Pod — `多层映射·和弦·Edge背键星舱`**: Active game profile (`自动/手动`), `0DF2` Edge paddle quick-binds, Split-Click & 4-Way Swipe toggles, and `[展开完整键表]` modal drawer.

### Edition F (`js/editions/console.js`, `?edition=console`): 「精密母带推子台」(Tactile Channel-Strip Rack)
- **Core Spatial Concept**: Inspired by **Teenage Engineering × Mastering Mixing Consoles** — zero tabs, zero hidden drawers, **5 parallel vertical hardware channel strips** side-by-side (`1140px × 620px`) with vertical faders and real-time segmented LED/champagne level meters!
- **Layout (Top Master Transport Header + 5 Equal-Height Vertical Channel Strips)**:
  - **Top Master Bridge (`56px`)**: Compact DualOrb Venn meter, Active Profile & Foreground App readout, Master Pause, `1000 Hz / p99` tabular readout, `已隐藏` isolation latch, `0DF2` Edge Persona latch.
  - **Strip 01 · `PROTOCOL & ISOLATION`**: Vertical 5-jewel illuminated latch buttons (`Xbox 360`, `Direct`, `Virtual DS5/DSE`, `Keyboard`, `DS4`), Guide key policy (`Auto/Native/Off`), USB/BT per-transport memory indicator.
  - **Strip 02 · `ADAPTIVE TRIGGERS (L2 / R2)`**: Dual vertical travel/force faders (`Start`, `Force`, `Snap`) with live vertical trigger-pull meter bars, `Off / Feedback / Weapon / Bow / Vibration` selector, L2=R2 Link switch, `Override Native` switch, `[PULSE TEST]`.
  - **Strip 03 · `ANALOG STICKS & GYRO`**: Vertical faders for `L-Deadzone`, `R-Deadzone`, `Curve Exponent (1.0–2.8)`, live XY crosshair scope, and `Gyro: Off / RightStick / Mouse / FlickStick` + `[CALIBRATE]`.
  - **Strip 04 · `HAPTICS & PIPEWIRE 4CH`**: Vertical faders with live segmented VU peak meters for `Rumble %`, `Speaker % (or Auto)`, `A2H Gain`, `A2H Lowpass (60–300Hz)`, plus `BT 0x36 Speaker/Headset` & `Mic Target` switches.
  - **Strip 05 · `LAYERS, CHORDS & PADDLES`**: Layer latch (`Base / Combo / Hold`), tactile quick-bind slots for `Paddle L`, `Paddle R`, `Fn L`, `Fn R`, `Touch Left/Right`, plus active Two-Key Chords & 4-Way Swipe pills.

### Edition G (`js/editions/arc_dock.js`, `?edition=arc_dock&slot=triggers|protocol|sticks|audio|mapping`): 「SteamOS 战中底部战术坞」(In-Game Bottom Tactical HUD Dock)
- **Core Spatial Concept**: Solves SteamOS Gaming Mode's biggest UX pain point — a right-side QAM covers 30% of the game HUD vertically, while a fullscreen studio hides the game crosshair so you can't *test* your aim curve or trigger resistance in-game while tuning!
- **Layout (Framed inside `1280×800` SteamOS game viewport)**:
  - **Top 66% (`1280×528`)**: Unobstructed live simulated FPS/Action game viewport (with interactive aiming reticle / trigger firing feedback widget so clicking or pulling a trigger right in the browser lets you test aim curves & trigger snap live!).
  - **Bottom 34% (`1220×244`, floating `14px` above bottom edge)**: Sleek matte-graphite **Tactical Bottom Dock** (`border-radius: 22px`, `backdrop-filter: blur(20px)`):
    - **Left Anchor (`230px`)**: Compact DualOrb Venn + 5-jewel quick ring + Battery & `BT 0x36 / 1000Hz` pill.
    - **Center Live Deck (`730px`)**: Controlled by `[L1]` / `[R1]` bumper pills (`协议与隔离` / `实时扳机试射与阻尼` / `准星曲线与体感` / `背键与触板快绑` / `4ch触觉混音`), showing horizontal wide-aspect interactive curves (e.g. a wide live L2/R2 trigger pull trace showing your finger crossing the `Weapon 0x25` / `Bow 0x22` wall in real time!).
    - **Right Quick Latches (`220px`)**: `隐藏物理`, `Edge 0DF2`, `A2H 触觉`, and `[△ 存为当前游戏方案]`.

### Edition H (`js/editions/palette_ide.js`, `?edition=palette_ide&q=...&cat=all|protocol|triggers|sticks|mapping|audio|system`): 「键盘流命令面板 + 三栏极客台」(Niri Command Palette & 3-Pane Pro Inspector)
- **Core Spatial Concept**: Tailored specifically for a **NixOS + Niri keyboard-centric power user** (`Mod+D`):
  - **Top Instant Fuzzy Command Bar (`54px`)**: Auto-focused search/command input (`输入命令或搜索参数，如: "1000", "bow", "edge", "xbox", "flick", "hide", "a2h"...`) with instant keyboard shortcut badges (`1–5` switch protocol, `Ctrl+H` toggle hide, `Ctrl+E` toggle Edge `0DF2`, `/` focus search). Typing filters or surfaces instant 1-Enter execution cards!
  - **Clean 3-Pane Asymmetric Pro Workspace (`1120px × 610px`)**:
    - **Left Pane (`190px` Category Tree)**: Clean keyboard-navigable domain list with live status badges (`协议 · DS5`, `扳机 · Bow`, `摇杆 · Precision`, `映射 · 2 和弦`, `音频 · A2H 开`, `方案 · 全局`, `诊断 · 1000Hz`).
    - **Center Pane (`590px` Spacious Parameter Stream)**: Clean, zero-clutter parameter rows & interactive curve canvases (filtered live when typing in the Command Bar!).
    - **Right Pane (`310px` Always-On Live Telemetry & DualOrb Monitor)**: Live DualOrb Venn, real-time 47-byte OutputArbiter state summary (`Rumble L/R`, `Trigger Mode Byte 0x22/0x25`, `Mic LED`, `Lightbar RGB`), live `p50/p95/p99` polling histogram, and `[测试震动] [测试扳机] [测试扬声器]` buttons.

---

## Integration & Verification
1. Wire all 9 views (`wing`, `anatomy`, `steamos`, `bento`, `orbital`, `console`, `arc_dock`, `palette_ide`, `classic`) cleanly into the Top Studio Comparison Bar (use a clean, compact two-group or scrollable pill switcher so all 9 edition tabs fit crisply without wrapping messily at `1440px–1600px`!).
2. Extend `ui/web-lab/verify_studio.py` to test **every single one of the 9 editions** (plus key sub-states) in headless `google-chrome --headless=new`, asserting:
   - `0` JS errors / failed requests
   - `0` horizontal document overflow
   - `0` vertical overflow inside SteamOS `360x800` QAM and `1220x244` Bottom Tactical Dock
   - Clean English (`&lang=en`) and Chinese (`&lang=zh`) rendering
3. Append Wave 2 summary & verification results to `docs/tasks/T21-report.md` (or `docs/tasks/T22-report.md`).
