# T18 — Standalone Overlay Settings Sync, NixOS Module Decoupling & SteamOS Delivery Hardening

## Goal
Fix ALL overlay, NixOS module, and SteamOS packaging/CI findings (`U3`, `D1`–`D5`, `H5`) identified in `docs/AUDIT-REPORT.md`.

Read `docs/AUDIT-REPORT.md` sections `H5`, `U3`, `D1`–`D5` carefully before coding!

## Scope & Owned Files (STRICT — parallel worker `df-core` owns `crates/dualfusion-proto`, `crates/dualfusion-core`, `crates/dualfusion-daemon`, `crates/dualfusion-cli`)
- `crates/dualfusion-overlay/src/**`
- `nix/nixos-module.nix`
- `nix/hm-module.nix`
- `nix/package.nix`
- `packaging/steamos/**`
- `.github/workflows/ci.yml`
- `.github/workflows/release-steamos.yml`

**DO NOT touch**: `crates/dualfusion-proto/*`, `crates/dualfusion-core/*`, `crates/dualfusion-daemon/*`, `crates/dualfusion-cli/*`, `ui/*`, `/etc/nixos/*`.

## Detailed Requirements

### 1. U3 — Standalone `dualfusion-overlay` Honors `AppSettings` (`hud_enabled`, `hud_anchor`, `radial_anchor`)
- In `crates/dualfusion-overlay/src/ipc_client.rs` & `backend/mod.rs` & `renderer.rs`:
  - Fetch `get_app_settings` on connect/reconnect (and refresh periodically or on `state` events when `app_settings` changes — note: `get_app_settings` returns `{"id":..., "status":"ok", "data": { "hud_enabled": bool, "hud_anchor": "...", "radial_anchor": "..." }}`).
  - **Respect `hud_enabled`**: when `hud_enabled == false`, DO NOT generate or render status HUD toasts! (Radial wheel still opens normally when triggered.)
  - **Independent anchors**: use `radial_anchor` (from `radial.anchor` / `app_settings.radial_anchor`) when the radial wheel is open, and `hud_anchor` (from `app_settings.hud_anchor`) when showing a standalone HUD toast! Never overwrite HUD toast placement with a closed radial snapshot's anchor!
  - Add unit tests in `crates/dualfusion-overlay` verifying `hud_enabled: false` suppresses toasts and `hud_anchor` vs `radial_anchor` position independently across all 7 screen anchors.

### 2. D1 — Decouple NixOS Module Options & Add `dualfusion-poll-helper` (`nix/nixos-module.nix`, `nix/package.nix`, `nix/hm-module.nix`)
- In `nix/nixos-module.nix`:
  - **Decouple `enableHidHideAcl` from `/dev/uhid` & `/dev/uinput` udev rules**: base virtual controller udev rules (`/dev/uhid`, `/dev/uinput`, Sony hidraw `dualfusion` group) MUST stay active whenever `services.dualfusion.enable = true`, regardless of `enableHidHideAcl`! Only the `dualfusion-acl-helper` security wrapper should be gated by `enableHidHideAcl`.
  - **Decouple `enableRtkit` from `boot.kernelModules = [ "uhid" "uinput" ]`**: kernel module loading must stay active whenever `services.dualfusion.enable = true`, regardless of `enableRtkit`!
  - Add a clean optional `enableRuntimeOverclockHelper` (default `true`) that installs a tiny, strictly audited static C binary `dualfusion-poll-helper` in `nix/package.nix` (similar to `dualfusion-acl-helper`, restricted to `group = "dualfusion"`, `permissions = "u+rx,g+x,o="` with `setuid = true` or `CAP_SYS_ADMIN`? Better: keep it ultra-minimal — a tiny C binary with ONLY `CAP_DAC_OVERRIDE`? No, writing `/sys/module/usbhid/parameters/jspoll` and `/sys/bus/usb/drivers/usbhid/{unbind,bind}` requires root euid or `CAP_DAC_OVERRIDE`; use a strictly-validated 90-line static C helper that ONLY accepts `"1"` or `"0"`, ONLY opens `/sys/module/usbhid/parameters/jspoll`, and ONLY unbinds/binds USB interfaces whose parent `idVendor == 054c` and `idProduct == 0ce6 || 0df2`! Zero `system()`, zero `exec()`, zero user-supplied paths!).
- Verify `nixfmt --check` and `nix flake check` (all flake checks pass, and `packages.daemon` closure still has 0 Wayland/X11/Qt/Node!).

### 3. D2 + D3 + D4 + H5 — SteamOS Packaging, Verification & Transactional Upgrade (`packaging/steamos/*`, `.github/workflows/*`)
- **D4 (Fail-closed SHA256 verification + Release Tag Binding)**:
  - In `packaging/steamos/bootstrap.sh`:
    - Require external `.sha256` verification by default (fail closed if `.sha256` download fails, unless explicit `--allow-unverified` flag is passed!).
    - Also verify external `.sha256` (if present beside `--archive` or fail unless `--allow-unverified`) in local archive mode!
  - In `.github/workflows/release-steamos.yml`:
    - On `workflow_dispatch`, check out the exact `inputs.tag` ref (`ref: ${{ inputs.tag || github.ref }}`) and verify `git rev-parse` matches the requested tag before building & releasing!
- **D2 + D3 (Atomic Staging, Upgrade Service Restart & Clean Uninstall Accounting)**:
  - In `packaging/steamos/install-steamos.sh` & `common.sh`:
    - Stage extracted payload into a temporary directory on the same filesystem first and replace binaries atomically (`mv -f`) so partial failures never corrupt an existing install.
    - When upgrading an already-active `dualfusiond.service` / `dualfusion-overlay.service` (outside `--prefix` sandbox), run `systemctl --user try-restart dualfusiond.service dualfusion-overlay.service` so the running daemon immediately matches the newly installed binaries!
  - In `packaging/steamos/bootstrap.sh` & `uninstall-steamos.sh`:
    - Track all files installed by `bootstrap.sh` under `~/.local/share/dualfusion-steamos/scripts/` in the receipt (or clean them cleanly in `uninstall-steamos.sh`) and warn explicitly if a user-modified systemd unit is retained while binaries were removed!
- **H5 (Honest SteamOS Isolation Documentation & Rules)**:
  - Update `packaging/steamos/STEAMOS-INSTALL.md` / `docs/STEAMOS-INSTALL.md` and `70-dualfusion.rules` comments honestly explaining SteamOS's `evdev` grab + Steam Input interaction without overclaiming ACL capability on immutable rootfs.
- **D5 (CI Gate Expansion)**:
  - Update `.github/workflows/ci.yml` to run `./packaging/steamos/test-sandbox.sh` and `shellcheck packaging/steamos/*.sh` as mandatory CI checks!

## Verification Commands
Run inside `nix develop --command ...`:
```bash
cargo fmt --check
cargo clippy -p dualfusion-overlay --all-targets -- -D warnings
cargo test -p dualfusion-overlay
shellcheck packaging/steamos/*.sh
./packaging/steamos/test-sandbox.sh
nixfmt --check flake.nix nix/*.nix
```
Write a concise report to `docs/tasks/T18-report.md`.
