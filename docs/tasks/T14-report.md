# T14 — SteamOS Decky settings sync

Implemented under `ui/steamos-decky/` (paths below relative to that directory).

- **Bridge:** stdlib-only T11 calls and typed Decky bindings (`main.py:181`, `src/bridge.ts:133`). Profile mutations keep numeric envelope `id` separate from optional `profile_id`; `set_audio_route` maps to `audio_route`. Socket tests cover selectors, nested patches, errors and trigger DTOs (`tests/test_bridge.py:82`, `tests/test_bridge.py:148`).
- **QAM:** the Controls dropdown shows one editor at a time (`src/index.tsx:136`). Per-stick curves/deadzones, rapid triggers, gyro, touchpad, lightbar and desktop preset are in `src/components/AxesFeelPanel.tsx:39`. Profile switching, confirmed reset/delete, HUD, radial and Bluetooth settings are in `src/components/AppSettingsPanel.tsx:18`. Saving `bt_audio_headset` applies the live route and persists it.
- **Triggers and diagnostics:** `src/components/TriggerPanel.tsx:16` converts stored effects to v1 DTOs for independent or synced editing, with profile/global scope. `src/components/DiagnosticsModal.tsx:15` adds system checks, live OpsLog with clear, and an on-demand, paginated daemon-redacted report.

## Verification

Python from the repo root; remaining commands from `ui/steamos-decky/`:

```text
python3 -m unittest discover -s ui/steamos-decky/tests -v → exit 0 · 17 passed; OK
npx tsc --noEmit → exit 0 · TypeScript: No errors found
npm run build → exit 0 · created dist/index.js in 637ms
node tests/check-bundle.mjs → exit 0 · PASS Decky ESM registration, SVG icon and 32 RPC bindings
```

Also passed ad hoc checks against the existing `target/debug/dualfusiond --mock` with private XDG directories and socket: radial options, settings, named profile readback, axes/feel, calibration, trigger scopes, health, log limit/clear, report redaction and reset/delete fallback. A Node simulation of the built QAM handlers checked edits, global deletion protection and diagnostic navigation with stubbed Decky/React globals.

Not verified on real SteamOS/Decky: 800p layout, physical gamepad focus navigation, controller effects or Bluetooth audio.
