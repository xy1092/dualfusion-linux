# DualFusion Linux — Agent Engineering Rules

This repository is engineered with an **Architect + Coder** workflow:
- Architecture, IPC contracts, and task briefs live in `ARCHITECTURE.md`, `docs/PROTOCOL.md`, `docs/ROADMAP.md`, and `docs/tasks/T*.md`.
- Implementation agents (`pi` / `gpt6.3astra`) execute scoped task briefs with full verification.

## Hard Rules

1. **Follow the Architecture & Contracts**:
   - Read `ARCHITECTURE.md` and `docs/PROTOCOL.md` before changing public types, IPC schemas, or HID byte layouts.
   - Never break the `dualfusion-ipc` JSON wire protocol without updating `ARCHITECTURE.md`.
2. **Zero-Driver-Hell Linux Native Philosophy**:
   - Virtual DualSense / Edge uses Linux `uhid` (never out-of-tree kernel modules).
   - Virtual Xbox 360 / DS4 / Keyboard+Mouse uses Linux `uinput`.
   - Physical controller isolation uses `EVIOCGRAB` + dynamic `hidraw` ACL / udev permissions.
   - Bluetooth 4ch HD haptics (`0x32`), wireless speaker/headset (`0x36` Opus), wireless mic (`0xD4`), and Audio-to-Haptics use native **PipeWire** nodes.
3. **Hard Real-Time Discipline (Rust)**:
   - Zero heap allocations (`Vec::new`, `String::from`, `format!`) inside hot input/haptics loops (`1000Hz` HID read loop and `10.667ms` BT pacer).
   - Use fixed-size arrays, lock-free SPSC rings, and atomics for cross-thread audio/telemetry transfer.
   - Rust code must pass `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
4. **Dual-Target First-Class Support (NixOS + SteamOS)**:
   - Never hardcode NixOS-only paths (`/run/current-system/...`) or SteamOS-only paths (`/home/deck/...`) in Rust code; discover runtime paths via XDG (`XDG_RUNTIME_DIR`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`) and standard Linux sysfs/devtmpfs.
   - SteamOS packaging must never require mutating the read-only rootfs (except persistent `/etc/udev/rules.d`).
5. **Testing Without Hardware Attached**:
   - Every protocol codec, mapping rule, touchpad gesture/inertia model, Audio-to-Haptics DSP stage, `PsChordGuard`, `MuteTapDetector`, `RadialSession`, and IPC round-trip must have deterministic unit/simulation tests that pass **without** a physical DualSense or Steam Deck connected.
   - Keep a virtual/mock controller mode (`dualfusiond --mock`) so UI frontends (iNiR plugin, Decky plugin, Gamescope overlay) can be developed and visually verified without hardware.
6. **Attribution & Clean-Room Reference**:
   - MIT licensed. Protocol notes in `docs/PROTOCOL.md` reference `AkiR1n/DualFusion` (MIT). Preserve clean Rust idioms rather than mechanical C# translations.
7. **Safety & Direct Execution**:
   - Never modify `/etc/nixos` directly from this repo (and avoid touching `/etc/nixos/*` paths in shell commands to avoid permission prompts). NixOS integration is exported via `flake.nix` modules and tested in isolation first.
   - **Implement code directly in this session** — do NOT delegate coding to subagents (`subagent` tool), because this pane is explicitly pinned to `group/gpt6.3astra` as the primary coder.
