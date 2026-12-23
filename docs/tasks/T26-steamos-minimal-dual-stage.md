# T26: SteamOS Decky Plugin — Minimalist Dual-Stage QAM + 1280×800 Live-Curve Studio

## Goal
Upgrade the production SteamOS Decky Loader plugin (`ui/steamos-decky/`) from a single scrolling QAM sidebar into the finalized **Minimalist Dual-Stage SteamOS UI**:
1. **Stage 1 — Ultra-Clean 360px QAM Sidebar (`src/index.tsx`)**: Zero scrolling wall of sliders; only high-frequency mid-game controls fit cleanly at a glance.
2. **Stage 2 — Minimalist 1280×800 Fullscreen Studio (`src/components/DeckStudio.tsx`)**: Spacious 7-inch Deck / 10-foot TV layout with `L1 / R1` 5-tab navigation, **clean side-by-side dual curves (`L2 | R2` and `Left | Right Stick`) with live hardware pull/position telemetry (`api.axes`)** — **NO bloated 3D firing range mini-game**!
3. Unified DualFusion visual identity matching NixOS: matte graphite (`#16181D` / `#1B1E26` / `#222630`), warm champagne gold (`#DDB898`), and 5 Tactile Jewel protocol colors (`#28C76F` Xbox, `#2DD4BF` Direct, `#5B6EF5` DS5, `#D9822B` Keyboard, `#E04F7B` DS4).

## Owned Files (and Boundaries)
- **ONLY edit files inside `ui/steamos-decky/`** (and write completion summary to `docs/tasks/T26-report.md`).
- **DO NOT touch** `crates/`, `ui/inir-plugin/`, `packaging/`, `nix/`, or `/etc/nixos/`.
- **DO NOT change `main.py` RPC method signatures** unless strictly required (`tests/check-bundle.mjs` enforces exact 1:1 parity between `bridge.ts` callables and `main.py` async methods!).
- Keep code clean, direct, and non-defensive.

## Hard Verification Contracts (MUST NOT BREAK)
1. `npm run typecheck` (`tsc --noEmit`) — 0 errors.
2. `npm run build` (`rollup -c --failAfterWarnings`) — 0 warnings, 0 errors.
3. `npm test` (`node tests/check-bundle.mjs`) — MUST pass! Note that `check-bundle.mjs` stubs ONLY `callable` on `window.__DECKY_SECRET_INTERNALS_...` (do NOT call `routerHook.addRoute` unconditionally at module/plugin registration time; launch `DeckStudio` via `showModal(<DeckStudio ... />)` from `@decky/ui` just like `DiagnosticsModal.tsx` does, which works reliably in both Decky runtime and `check-bundle.mjs`!).
4. `python3 -m unittest discover -s tests` inside `ui/steamos-decky/` — all Python backend tests MUST pass.

## Functional & Visual Requirements

### 1. Stage 1 — Minimalist 360px QAM Sidebar (`src/index.tsx`, `DualOrbHeader.tsx`, `ModeSelector.tsx`)
Replace the cramped `Choice` section switcher that dumped 40+ settings inside the narrow QAM with a crisp, zero-bloat quick-control sidebar:
- **Header (`DualOrbHeader.tsx`)**: Tactile DualOrb + Controller model & battery % + Transport badge (`USB · 1000 Hz` / `BT 0x36` / `Offline`) + active Steam AppID & profile pill (`Steam · <appid>` / `Profile · <name>`).
- **5-Jewel Protocol Bar (`ModeSelector.tsx`)**: Clean 5-button protocol switcher (`Xbox`, `Direct`, `DS5`, `Keys`, `DS4`) styled with each protocol's jewel accent color and active glow.
- **Core Mid-Game Sliders** (only 2!):
  - **Rumble intensity** (`0–100%`)
  - **Speaker volume** (`Auto / 0–100%`)
- **Quick Toggle Grid** (compact 2-column / clean toggles for high-frequency features):
  - **Hide Physical Controller** (`hide_physical`, with honest `isolation_degraded` warning text when applicable)
  - **USB 1000 Hz** (one-tap toggle using `api.pollInfo` / `api.control("poll_1000hz" / "poll_default")` with honest capability note if unprivileged)
  - **Edge Persona · 0DF2** (`edge_persona`)
  - **Desktop A2H Haptics** (`a2h_enabled`)
  - **Xbox Series · 0B13 Impulse Triggers** (`xbox_impulse_triggers`, synced with active profile!)
- **Primary Studio Launch & Quick Actions**:
  - Prominent warm-champagne **`Open Fullscreen Studio`** button → calls `showModal(<DeckStudio ... />)` opening on Overview (or Triggers).
  - **`Save Foreground Profile`** button (enabled when `snapshot.foreground` is present).
  - Compact footer hint: `Hold DualSense Mute for in-game radial compass`.

### 2. Stage 2 — Minimalist 1280×800 Fullscreen Studio (`src/components/DeckStudio.tsx` + `src/components/CurveGraph.tsx`)
Rendered inside `@decky/ui` `ModalRoot` (styled full-bleed dark graphite `#15171E` with warm champagne `#DDB898` highlights, responsive to `1280×800` Deck screen and 1080p/4K TV):
- **Top Navigation Bar**:
  - `L1` button + 5 crisp numbered tabs + `R1` button:
    - `01 Overview & Profiles`
    - `02 Adaptive Triggers`
    - `03 Sticks & Gyro`
    - `04 Bindings & Paddles`
    - `05 BT 4ch & Diagnostics`
  - Keyboard/gamepad `L1`/`R1` (or `Q`/`E` / `ArrowLeft`/`ArrowRight` on tab bar) switches tabs smoothly; `Close` button returns to QAM.
- **Tab 01 — Overview & Profiles**:
  - Left column: Large `DualOrbHeader` + 5-Jewel `ModeSelector` + Isolation/1000Hz status + Rumble & Speaker sliders.
  - Right column: Game profiles list, Auto-switch toggle, Save foreground profile, Switch/Delete profile, and quick jump to `02 Adaptive Triggers`.
- **Tab 02 — Adaptive Triggers (Minimalist Side-by-Side L2 | R2 Dual Curves + Live Telemetry)**:
  - **NO 3D target range!** Instead, spacious side-by-side **L2** and **R2** cards:
    - Each card embeds **`CurveGraph.tsx` (`kind="trigger"`)**: crisp SVG graph rendering the active DualSense adaptive trigger resistance profile (`Off`, `Continuous`, `Section`, `Weapon`, `Bow`, `Vibration`, etc. with start/end/force shading) + a **live vertical golden pull-travel line** driven by `api.axes()` polling (e.g. `100ms` while Tab 02/03 is active) so squeezing the physical L2/R2 moves the live golden line across the resistance wall in real time!
    - Clean controls per trigger: Effect selector, Start, End/Zone, Force, Hair trigger, Rapid trigger.
  - Bottom compact deck:
    - `L2 / R2 Sync` toggle, `Override Native Triggers` toggle (`NativeTriggerToggle`), **`Xbox Series · 0B13 Impulse Triggers` toggle + Impulse Strength slider**, and **`Test Trigger Pulse`** button!
- **Tab 03 — Sticks & Gyro (Minimalist Side-by-Side Left | Right Dual Curves + Live Dot)**:
  - Spacious side-by-side **Left Stick** and **Right Stick** cards:
    - Each card embeds **`CurveGraph.tsx` (`kind="stick"`)**: crisp SVG response curve (`Linear`, `Precision`, `Aggressive`, `S-Curve`, `Custom` exponent, shaded deadzone & anti-deadzone regions) + a **live golden hardware input dot** driven by `api.axes()` telemetry so tilting your physical sticks moves the dot along the curve in real time!
    - Clean controls per stick: Curve preset, Deadzone, Anti-deadzone, Custom Exponent.
  - Bottom compact deck: `Swap Sticks` toggle, Gyro mode (`Off / Stick Gyro / Gyro Mouse / Flick Stick`), and Gyro sensitivity!
- **Tab 04 — Bindings & Paddles**:
  - Clean 2-column layout hosting button/paddle remapping (including **DualSense Edge `0DF2`** Left/Right Paddle & Fn L/R targets), `Edge Persona · 0DF2` toggle, and Touchpad mode (`Native / Mouse / Dial`).
- **Tab 05 — BT 4ch & Diagnostics**:
  - Left column: PipeWire 4ch Audio-to-Haptics (`HapticsAudioPanel` controls: A2H enable, High-pass / Low-pass band, Gain, Threshold, Speaker vs Headset route, BT Mic toggle).
  - Right column: Diagnostics & Hardware Self-Test (reusing the real IPC queries from `DiagnosticsModal.tsx`: USB 1000Hz polling status & toggle, HID physical isolation status, Bluetooth 0x36 / 4ch transport health, `SystemHealth`, `Test Pulse`, `Test Speaker`, and diagnostic report copy/view!).
- **Bottom Native Prompt Bar**:
  - Clean SteamOS-style legend: `L1 / R1 Switch Tab` · `A Select` · `B Close Studio` · `X Test Pulse` · `Y Save Profile` (with clickable buttons for touch/mouse too!).

### 3. Clean Component Reuse & Zero Dead Code
- Reuse `bridge.ts`, `useSliderPatch.ts`, `Choice.tsx`, `NativeTriggerToggle.tsx`, and keep `DiagnosticsModal.tsx` working (or delegate to shared diagnostic view) so there are zero TypeScript unused warnings (`rollup -c --failAfterWarnings`).

## Verification Commands (MUST ALL PASS)
Run inside `/home/xy/projects/dualfusion-linux/ui/steamos-decky`:
1. `npm run typecheck`
2. `npm run build`
3. `npm test`
4. `python3 -m unittest discover -s tests`

Write a concise summary of changed files and exact verification results to `docs/tasks/T26-report.md`.
