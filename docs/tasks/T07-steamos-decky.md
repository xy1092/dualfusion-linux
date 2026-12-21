# Task T07: SteamOS Flagship — Decky Loader Plugin (`ui/steamos-decky/`)

## Objective

Build the complete **SteamOS Gaming Mode Decky Loader Plugin** in `ui/steamos-decky/` so Steam Deck / SteamOS users get a first-class QAM (Quick Access Menu) experience backed directly by `dualfusiond` over `$XDG_RUNTIME_DIR/dualfusion.sock`.

## Owned Files

- `ui/steamos-decky/**`
- `docs/tasks/T07-report.md`

Do NOT modify Rust crates.

## Technical Requirements

### 1. Decky Plugin Structure
Standard Decky Loader v1/v2 plugin layout:
- `ui/steamos-decky/plugin.json` (`name: "DualFusion"`, `author`, `flags: []`, `api_version: 1`, `publish` metadata)
- `ui/steamos-decky/package.json` (`@decky/ui`, `@decky/api`, TypeScript, Rollup/Vite bundle -> `dist/index.js`)
- `ui/steamos-decky/main.py` — Thin async Python backend (standard library `asyncio` Unix domain socket client only — zero third-party Python deps so it works out-of-the-box on immutable SteamOS!).
  - Bridges Decky callable methods directly to `dualfusion-ipc` v1 (`get_state`, `set_mode`, `set_paused`, `set_hide_physical`, `set_rumble`, `set_speaker_volume`, `set_mic_mute`, `set_audio_to_haptics`, `set_triggers`, `trigger_test`, `profile_save_for_foreground`, `get_bt_debug`, `get_daemon_health`).
  - Starts/reconnects cleanly if `dualfusiond` restarts; returns structured offline status with one-click daemon start hint if `dualfusiond` is not running.
- `ui/steamos-decky/src/`:
  - `index.tsx` — Registers QAM sidebar panel + dual-orb SVG title icon + Steam `Router`/running-app AppId listener that notifies `dualfusiond` (or displays the active Steam game profile).
  - `components/DualOrbHeader.tsx` — Crisp SVG Tactile Jewel dual-orb header (input model + battery arc, output protocol enamel + glyph, polling Hz badge, USB/BT pill).
  - `components/ModeSelector.tsx` — 5-mode selector (`Direct`, `Xbox 360`, `DS4`, `Keyboard`, `Virtual DS5`) with per-transport Wired/BT memory indicators.
  - `components/HapticsAudioPanel.tsx` — Rumble slider, BT 4ch HD Haptics & Speaker Volume slider, **Audio-to-Haptics DSP** toggle + gain/lowpass sliders, Hardware Mute LED sync target selector.
  - `components/TriggerPanel.tsx` — Adaptive trigger quick presets (`Off`, `Light Resistance`, `Hair Trigger`, `Weapon Click`, `Machine Pulse`, `Game Passthrough`) + L/R sync toggle.
  - `components/DiagnosticsModal.tsx` — Live polling rate (`Hz`, `p50/p99 μs`), BT `0x31`/`0x32`/`0x36`/`0xD4` counters, one-click hardware test buttons (`Haptics Both`, `Speaker Chime`, `Trigger Pulse`), and overlay status.

### 2. Build & Test Without a Steam Deck
- Keep frontend dependencies clean and lockable (or self-contained TypeScript build with clean type shims if offline, AND real `@decky/ui` external rollup config matching Decky Loader plugin conventions!).
- Write Python unit tests (`ui/steamos-decky/tests/test_bridge.py`) that spin up a mock Unix domain socket speaking `dualfusion-ipc` v1 NDJSON and verify every `main.py` RPC method end-to-end!
- Verify TypeScript compilation (`tsc --noEmit`) and bundle build (`dist/index.js` emitted cleanly).

## Verification Commands

```bash
python3 -m py_compile ui/steamos-decky/main.py
python3 -m unittest discover -s ui/steamos-decky/tests -v
# Plus TypeScript typecheck & bundle build inside nix develop (nodejs/pnpm/npm)
```

## Definition of Done
- `main.py` passes syntax check and full unit test suite against mock IPC socket.
- Frontend TypeScript compiles cleanly and produces `ui/steamos-decky/dist/index.js` (or verified build script).
- Write concise report to `docs/tasks/T07-report.md`.
