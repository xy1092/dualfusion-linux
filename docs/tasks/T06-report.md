# T06 — DualFusion in-game overlay

Implemented `dualfusion-overlay` (workspace: `Cargo.toml:8`, `Cargo.lock:138`). Source paths below are relative to `crates/dualfusion-overlay/src/`.

- `renderer.rs:28,139,225,339,397,442,489,560` and `renderer/paths.rs:143`: shared tiny-skia CPU rasterizer, protocol colors, procedural glyphs and lettering (no fonts), five pop-out wedges, stick arc, slider, action badges, battery strip and dual-orb toast. Sector order and slider units match `crates/dualfusion-core/src/radial.rs:143,223,265`.
- `main.rs:15`, `ipc_client.rs:47,124,174`: headless snapshot before display/IPC startup; otherwise subscribe to state + radial at `$XDG_RUNTIME_DIR/dualfusion.sock`. Bounded NDJSON, latest-scene handoff, exponential reconnect and edge-triggered mode/profile/low-battery notifications.
- `backend/mod.rs:26,52,107,130,164`: auto prefers Gamescope hints/atom with X11, then layer-shell, then X11 fallback. Explicit `--backend gamescope|wayland` does not silently switch. Elapsed-time animation targets 90 Hz, coalesces wakeups and blocks without a frame timer when idle. The IPC reader still receives daemon updates (`crates/dualfusion-daemon/src/ipc_server.rs:120`); not a claim of zero process CPU.
- `backend/gamescope_x11.rs:37,117,167,223`: ARGB override-redirect, no input focus, empty ShapeInput, external-overlay property, staged row uploads and unmap. `backend/wayland_layer.rs:52,100,177,228,251`: overlay layer, keyboard none, exclusive zone −1, empty input region, configure/ack and two release-tracked ARGB8888 SHM slots.

## Verification

```sh
export CARGO_HOME="$PWD/target/cargo-home"
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
nix develop -c cargo run -p dualfusion-overlay -- --snapshot /tmp/dualfusion-radial-preview.png --demo-sector xbox360
```

All passed. **112 passed, 0 failed, 0 ignored** across the workspace; **10 overlay tests**, 0 compiler/Clippy warnings (Nix printed the dirty-tree notice). Tests include all sector colors, paused/disconnected/toast frames, deterministic PNG decode, both ARGB byte orders, seven anchors on 1280×800 and 2560×1600, mocked backend selection, animation settling, notification edges and Unix socket resubscription. Release build also passed.

Independently decoded with ImageMagick and visually inspected. Verified transparent corners, all groups, selected Xbox arc and exact five sector colors. File, SHA-256 and pixel counts:

```text
/tmp/dualfusion-radial-preview.png 840 640 RGBA8 150884 bytes cca271cddd6b41fdeed6e286e0cb7604dcb16bc6adf6963d1b57d52d1d962e4e
transparent 241817 opaque 126746 partial 169037
```

Isolated release smoke runs with `dualfusiond --mock` + `dualfusionctl`: headless Weston without layer-shell fell back to XWayland; checked mapped geometry, properties, actual input shape, pixel readback, close/reopen and daemon restart. Nested Niri on Weston selected Wayland; verified overlay namespace, empty region, two buffers, destruction after fade and compact toast remap on mode change.

```text
XShape ShapeInput rectangles: 0
XGetImage ARGB ['0x0', '0xff111b2d', '0xff38bdf8', '0xff202e42', '0xff10b981']
GAMESCOPE_EXTERNAL_OVERLAY(CARDINAL) = 1
Client accepts input or input focus: False
Keyboard interactivity: none
idle Wayland trace delta 0
```

One high-refresh nested run logged 62 buffer attaches over 1002.061 ms (60.9/s); this measures submissions, not display FPS. Slower software compositor runs were release-limited. Native Gamescope verification was blocked before overlay startup: `/tmp/.X11-unix not owned by root or us` in the sandbox. SteamOS fullscreen composition, physical controller input and hardware frame pacing remain unverified.
