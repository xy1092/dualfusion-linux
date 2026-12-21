# Task T06: `crates/dualfusion-overlay` — Gamescope External Overlay & Universal Wayland Layer-Shell Radial Wheel

## Objective

Implement `crates/dualfusion-overlay` (binary `dualfusion-overlay`), a standalone, ultra-lightweight, zero-focus-stealing GPU/Skia renderer for DualFusion's **In-Game Precision 5-Sector Radial Wheel + Compact Dual-Orb Status Toast**, supporting BOTH:
1. **SteamOS Gaming Mode (`gamescope`)**: Transparent borderless X11 window on Gamescope's XWayland display with **`GAMESCOPE_EXTERNAL_OVERLAY = 1`** (and `GAMESCOPE_FPS_LIMIT` / non-focusable override-redirect / input-pass-through `XShape`), so it composites cleanly above fullscreen SteamOS games without stealing focus!
2. **Universal Linux Desktop (`wayland`)**: Native Wayland `wlr-layer-shell` surface (`Layer::Overlay`, `KeyboardInteractivity::None`, empty input region) so KDE (SteamOS Desktop Mode), Hyprland, Sway, and non-iNiR Niri desktops get the exact same in-game wheel!
3. **Auto-Detection + Headless Offscreen Snapshot Mode (`--snapshot <png>`)**:
   - Auto-selects `gamescope` backend when `GAMESCOPE_WAYLAND_DISPLAY` / `STEAM_GAMEPADUI` / `GAMESCOPE_EXTERNAL_OVERLAY` atom is detected, otherwise `wayland` layer-shell, otherwise X11 fallback.
   - `--snapshot <out.png>` renders a deterministic frame (radial open + highlighted sector + left slider + dual-orb toast) directly to PNG via `tiny-skia` so CI and visual regression verification work even without a display!

## Owned Files

- `Cargo.toml` (add `crates/dualfusion-overlay`)
- `crates/dualfusion-overlay/**`
- `docs/tasks/T06-report.md`

## Technical Requirements

1. **Shared Vector Renderer (`renderer.rs`, powered by `tiny-skia`)**:
   - Crisp anti-aliased rendering of:
     - **5-Sector Precision Radial Wheel**: Exact colors from `docs/PROTOCOL.md` (`#10B981`, `#38BDF8`, `#6366F1`, `#F59E0B`, `#F43F5E`), radial pop-out for selected sector, inner directional color arc, clean geometric vector glyphs (`A`, `◎`, `△`, `K`, `○`) drawn as crisp paths (no external system font dependency that could fail on minimal SteamOS!).
     - **Left Vertical Slider**: Smooth rounded bar with glow accent and tick marks (`Rumble` / `Speaker Vol` / `A2H Gain`).
     - **Right Action Hints & Bottom Battery Strip**: Clean vector badges (`△`, `□`, `×`, `○`, `R1`) and colored battery bar.
     - **Compact Dual-Orb Toast**: Briefly fades in at 7-position anchor on mode switch / battery warning / profile auto-switch (with iris-ring progress animation).
   - Smooth 60–120fps interpolation (`pop_out`, `alpha`, `slider_pos`, `iris_t`) driven by elapsed frame dt; sleeps completely (`0% CPU`) when both radial wheel and toast are hidden!
2. **IPC Client (`ipc_client.rs`)**:
   - Connects to `$XDG_RUNTIME_DIR/dualfusion.sock`, subscribes to `["state", "radial"]`, auto-reconnects with exponential backoff if daemon restarts.
3. **Gamescope X11 Backend (`backend/gamescope_x11.rs`)**:
   - Uses `x11rb` (pure Rust, zero C Xlib headaches!):
     - Finds 32-bit ARGB visual (`DEPTH=32`, `TrueColor`), creates borderless transparent window (`override_redirect` or `_NET_WM_WINDOW_TYPE_DOCK`/`NOTIFICATION` + `WM_TAKE_FOCUS` disabled), sets empty `shape::rectangles` input region so mouse/touch never gets intercepted.
     - Interns and sets `GAMESCOPE_EXTERNAL_OVERLAY` (`CARDINAL`, 32-bit, value `1`) on the window!
     - Uploads ARGB premultiplied `tiny-skia` pixmap via `put_image` / SHM only while visible.
4. **Wayland Layer-Shell Backend (`backend/wayland_layer.rs`)**:
   - Uses `smithay-client-toolkit` / `wayland-client` + `wayland-protocols-wlr` (`zwlr_layer_shell_v1`):
     - `Layer::Overlay`, `KeyboardInteractivity::None`, `exclusive_zone = -1`, empty `wl_region` for input pass-through, `wl_shm` double-buffered ARGB8888 surface.
     - Positions cleanly according to the 7-position anchor.

## Verification Commands (All Must Pass)

```bash
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
nix develop -c cargo run -p dualfusion-overlay -- --snapshot /tmp/dualfusion-radial-preview.png --demo-sector xbox360
```

Unit tests MUST verify:
- Offscreen renderer produces non-empty valid RGBA pixels for all 5 highlighted sectors, paused state, and toast state.
- 7-position anchor coordinate math for 1280x800 (Steam Deck) and 2560x1600 (ASUS TUF F16).
- Backend auto-selection logic (mocked env vars for Gamescope vs Wayland vs X11).
- Write concise report to `docs/tasks/T06-report.md`.
