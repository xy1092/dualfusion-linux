# T01 — Workspace, HID codecs and IPC v1

## Delivered

- `flake.nix`, `flake.lock`, `Cargo.toml`, `Cargo.lock`, `.gitignore`: pinned x86_64-linux dev shell and Rust 2024 workspace. The default package is a Cargo placeholder, not a daemon.
- `crates/dualflux-proto/`: `Cargo.toml`, `src/{lib,input,output,bt_audio,tests}.rs`, `src/tests/{audio,outputs}.rs`. Fixed buffers and caller-owned filter/sequence state; tests cover all basic BT counter values, USB/BT fields, trigger blocks, passthrough, packet bytes with independent zlib CRC vectors, mic demux and DSP.
- `crates/dualflux-ipc/`: `Cargo.toml`, `src/{lib,framing,tests}.rs`. Flat `id` + `op` requests as in `ARCHITECTURE.md:98-111` (implicit v1), `id` + `status` replies and `topic` + `data` events. The 1 MiB limit includes any terminator. The future socket reader must also bound its receive buffer.

## Verification

```sh
nix develop -c cargo --version
nix develop -c cargo fmt --check
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace
```

All exited 0 (cargo 1.99.0 (5f94df478 2026-08-27)). **33 unit tests passed, 0 failed**: 9 in `dualflux-ipc`, 24 in `dualflux-proto`. No controller required.

The sandbox's default Cargo cache was read-only; validation used `export CARGO_HOME="$PWD/target/cargo-home"`. Nix reported the uncommitted Git tree, not a Rust warning. Repeating the commands on a byte-identical source snapshot outside Git with a fresh target directory produced 0 warnings.

## Hardware boundary

`docs/PROTOCOL.md:98` asks for state in 0x32, but __KEEP_AKIR1N_DUALFLUX_REF__'s `BluetoothPacer.cs:833-879` sends haptics alone in 0x32 and uses 0x33 for padded state. In `crates/dualflux-proto/src/bt_audio.rs:92-109`, pass `None` for reference-compatible 0x32. The optional compact 47-byte state TLV is byte-tested only; firmware acceptance and physical USB/BT operation were not verified.
