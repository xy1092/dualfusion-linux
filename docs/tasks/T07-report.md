# T07 — SteamOS Decky plugin

Delivered under `ui/steamos-decky/` (paths below relative to that directory).

- `main.py:53–179`: stdlib asyncio, bounded v1 NDJSON over a fresh XDG Unix socket per call. No mutation replay. `get_bt_debug` waits for both the subscription acknowledgement and the sample. Includes `speaker_test` and `profile_list` (see `docs/tasks/T03-report.md:7`). Only the explicit start button and overlay unit check use `systemctl --user`, not controller IPC.
- `src/index.tsx:11–104`: QAM registration, Steam AppID listener, active profile and foreground save. The daemon owns foreground selection. The panel includes the SVG orbs, transport memories, haptics/DSP, mute, triggers and live diagnostics. Game Passthrough explicitly offers a whole-controller switch to Direct, not a fictitious per-trigger opcode (`src/components/TriggerPanel.tsx:15–45`).
- `rollup.config.mjs:9–23`: bundles the API and manifest, externalizes Decky's UI and React globals following [Decky's Rollup conventions](https://registry.npmjs.org/@decky/rollup/-/rollup-1.0.2.tgz). Real package types, no local shims.

## Verification from repo root

```sh
python3 -m json.tool ui/steamos-decky/plugin.json
python3 -m py_compile ui/steamos-decky/main.py
python3 -m unittest discover -s ui/steamos-decky/tests -v
nix develop --no-write-lock-file -c npm --prefix ui/steamos-decky ci --ignore-scripts
nix develop --no-write-lock-file -c npm --prefix ui/steamos-decky run typecheck
nix develop --no-write-lock-file -c npm --prefix ui/steamos-decky run build
nix develop --no-write-lock-file -c npm --prefix ui/steamos-decky test
```

Passed: 14 Python tests against a temporary Unix socket (systemd mocked), strict `tsc --noEmit`, Rollup with warnings fatal, and a Node smoke test with simulated Decky globals. Rebuilt from the lockfile in an empty temporary directory using cached packages (`npm ci --offline --ignore-scripts`):

```text
PASS Decky ESM registration, SVG icon and 16 RPC bindings
PASS clean locked install; identical dist/index.js: 21573 bytes
```

Also exercised the bridge against the existing `target/debug/dualfusiond --mock` on a private socket: all modes, pause/hide/mute, level and DSP readback, trigger presets/tests, speaker, BT counters and foreground profile save/list passed. No Rust build or host service changes. Nix reported a dirty Git tree.

`dist/index.js` is generated and ignored; build before packaging. Actual Decky/SteamOS rendering, user-unit activation, game overlay visibility and physical effects remain unverified.
