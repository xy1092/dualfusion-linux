# T26 — SteamOS dual-stage Decky UI

Paths below are relative to `ui/steamos-decky/`; component names are in `src/components/`.

- **QAM:** `src/index.tsx:12`, `DualOrbHeader.tsx:11`, `ModeSelector.tsx:4`, `Controls.tsx:57` and `src/styles.ts:2` replace the section switcher with the status header, jewel bar, rumble/speaker levels, quick switches, foreground save and Studio launch. USB uses the existing poll-info and runtime-toggle RPCs, not a measured-rate guess.
- **Studio:** `src/index.tsx:66` opens `DeckStudio.tsx:28` with `showModal`, not a router hook. `AppSettingsPanel.tsx:16`, `BindingsPanel.tsx:15`, `HapticsAudioPanel.tsx:8` and `DiagnosticsModal.tsx:8` cover profiles, Edge remaps, audio, hardware checks and report copy/view. `src/useController.ts:28` tracks the active profile independently of QAM visibility.
- **Curves:** `TriggerPanel.tsx:140`, `AxesFeelPanel.tsx:8` and `CurveGraph.tsx:47` show paired resistance and response graphs. `Choice.tsx:11`, `NativeTriggerToggle.tsx:4` and `src/useSliderPatch.ts:6` support compact editing and coalesced profile-specific patches.
- **Telemetry:** `DeckStudio.tsx:21` polls only on connected curve tabs (100 ms after each response). `src/bridge.ts:185` and `main.py:145` add one read-only `get_axes` binding for the existing v1 telemetry topic. No existing RPC signature changed. `tests/test_bridge.py:224` checks topic filtering and acknowledgement ordering.

## Verification

Final run in `ui/steamos-decky/`:

| Command | Exit | Warnings | Result |
| --- | ---: | ---: | --- |
| `npm run typecheck` | 0 | 0 | TypeScript passed, no diagnostics |
| `npm run build` | 0 | 0 | created dist/index.js in 720ms |
| `npm test` | 0 | 0 | PASS Decky ESM registration, SVG icon and 40 RPC bindings |
| `python3 -m unittest discover -s tests` | 0 | 0 | Ran 20 tests in 0.252s · OK |

`git diff --check -- .` passed. Additional one-off checks:

- Isolated `dualfusiond --mock` via the Python bridge: received neutral axes and verified profile patch/readback for button_map, left_stick, right_stick, swap_sticks, gyro, l2_trigger, r2_trigger, adaptive_triggers, xbox_impulse_triggers, edge_persona, audio_to_haptics.
- PASS built JSX (stub Decky/hooks): QAM launch, 5 tabs and wrap, curve-only polling, trigger extremes, stick dots, curve presets, Edge remap.

Not verified on a Steam Deck, in a live Decky/Steam session or with a physical controller. The JSX check used synthetic inputs, not visual or hardware testing.
