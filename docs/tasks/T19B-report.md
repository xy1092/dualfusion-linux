# T19-B — SteamOS Decky parity

Implemented in `ui/steamos-decky/`. Paths below are relative to that directory unless prefixed with `crates/`.

## Changes

- **Bridge:** `main.py:119,163,181,214` and `src/bridge.ts:160,169,189,193` bind `get_control_meta`, `poll_info`, `set_usb_polling`, `mute_target`, `clear_global_triggers`, `profile_export` and `profile_import`. Python remains stdlib-only. Profile export takes optional `profile_id`; import sends a JSON string and optional `target_profile_id`, separate from the numeric envelope ID. Wire tests: `tests/test_bridge.py:82,170,191`.
- **H13 / U6:** `src/components/HapticsAudioPanel.tsx:26,51` distinguishes Auto from 0% and binds a mic target without writing mute state. `src/useSliderPatch.ts:6` coalesces audio and stick edits, flushes pending work once on unmount and pins writes to the displayed profile. Profile patches support `speaker_volume: -1`; the standalone volume request is unsigned (`crates/dualfusion-ipc/src/lib.rs:130`).
- **U2:** `src/index.tsx:38,139` reloads on active profile or revision changes. `src/components/TriggerPanel.tsx:17,51,124` edits Bow, clears the global override and never switches output mode. Profile effects use the stored enum and explicit profile ID because `set_triggers` with profile scope follows the daemon's editing ID (`crates/dualfusion-daemon/src/control.rs:887,1483`). Global Bow uses the v1 raw block (`crates/dualfusion-daemon/src/control.rs:208`).
- **U3 / axes:** `src/components/AppSettingsPanel.tsx:73` saves HUD anchor independently of radial position and selects the daemon's language setting. This is a selector, not a translation of Decky itself. `src/components/AxesFeelPanel.tsx:53,64,67` adds gyro trigger mode, split touchpad click and Guide method. Both panels use `src/components/NativeTriggerToggle.tsx:4` for native trigger override.
- **U5:** `src/components/DiagnosticsModal.tsx:54,104` separates boot request, active module value and measured USB Hz. The runtime toggle respects capability and pending status, surfaces errors and labels simulation. The control + input log explicitly uses polling, not a subscription.

## Verification

From the repository root, both commands exited successfully:

```text
$ python3 -m unittest discover -s ui/steamos-decky/tests -v
Ran 19 tests
OK

$ nix develop --command bash -c 'cd ui/steamos-decky && npx tsc --noEmit && npm run build && node tests/check-bundle.mjs'
PASS Decky ESM registration, SVG icon and 39 RPC bindings
```

Additional local smoke checks (not part of the commands above):

- The Python bridge against the existing `target/debug/dualfusiond --mock` with temporary XDG directories passed mic rebinding, simulated polling on/off, settings, profile export/import, Auto, Bow and global clear. Floating-point profile values were compared with tolerance after observing f32 round-off.
- Node exercised the built handlers with stubbed Decky/React hosts and checked the Bow vector from `crates/dualfusion-proto/src/tests/outputs.rs:24`:

```text
PASS built handlers: mic bind only; Auto and nested audio coalesced; audio + stick cleanup each sent once to old-game
PASS built trigger handlers: pinned profile, untouched right, global clear, Bow golden + 2304 round trips
```

Not verified on Steam Deck hardware or in a live Decky UI. No physical USB rebind, polling-rate measurement or real microphone change was performed.
