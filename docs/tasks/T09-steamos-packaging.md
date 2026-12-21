# Task T09: SteamOS Zero-RootFS-Mutation Packaging & End-to-End Release Bundle (`packaging/steamos/`)

## Objective

Create the complete **SteamOS (Steam Deck / SteamOS 3.x / Bazzite)** packaging and installation system in `packaging/steamos/` that NEVER mutates the immutable root filesystem (`/usr`) and survives SteamOS OTA updates intact!

## Owned Files

- `packaging/steamos/**`
- `docs/STEAMOS-INSTALL.md`
- `docs/tasks/T09-report.md`

## Technical Requirements

1. **`packaging/steamos/70-dualfusion.rules`**:
   - Persistent udev rules placed in `/etc/udev/rules.d/70-dualfusion.rules` (writable & preserved across SteamOS A/B updates):
     - Grants `uaccess` / `0660` access on `/dev/uhid`, `/dev/uinput`, and Sony DualSense (`054c:0ce6`) / DualSense Edge (`054c:0df2`) USB & Bluetooth `hidraw` nodes.
2. **`packaging/steamos/systemd/dualfusiond.service` & `dualfusion-overlay.service`**:
   - User systemd units placed in `~/.config/systemd/user/` referencing `%h/.local/bin/dualfusiond` and `%h/.local/bin/dualfusion-overlay --backend auto` (auto-selects `gamescope` in Gaming Mode and `wayland` in Desktop Mode!).
   - Proper `After=pipewire.service`, `Restart=on-failure`, `PartOf=graphical-session.target`, and crash-safe cleanup.
3. **`packaging/steamos/install-steamos.sh` & `uninstall-steamos.sh`**:
   - Pure POSIX/bash, `set -euo pipefail`, passes `shellcheck` with zero warnings.
   - Supports `--prefix <dir>` / `--dry-run` / `--no-sudo` (so we can run a full sandboxed install+uninstall integration test in `/tmp` without touching the host!).
   - Installs:
     - Binaries (`dualfusiond`, `dualfusionctl`, `dualfusion-overlay`) -> `$HOME/.local/bin/`
     - Decky plugin (`ui/steamos-decky/` + `dist/index.js` + `main.py` + `plugin.json`) -> `$HOME/homebrew/plugins/DualFusion/` (when Decky is present or `--with-decky`)
     - Systemd user units -> `$HOME/.config/systemd/user/` + `systemctl --user enable --now`
     - Udev rules -> `/etc/udev/rules.d/70-dualfusion.rules` (only step needing `sudo`, skipped cleanly under `--no-sudo` with printed command)
     - Optional USB 1000Hz guide (non-destructive)
4. **`packaging/steamos/build-release-tarball.sh`**:
   - Packages compiled binaries + Decky plugin + systemd units + udev rules + installer into a single self-contained `dualfusion-steamos-x86_64.tar.gz` ready to drop onto any Steam Deck!
5. **`docs/STEAMOS-INSTALL.md`**:
   - Clear bilingual/Chinese guide covering SteamOS Gaming Mode (Decky + Gamescope Overlay), Desktop Mode, OTA persistence, and troubleshooting.

## Verification Commands (All Must Pass)

- `shellcheck packaging/steamos/*.sh` (if shellcheck available; run via `nix shell nixpkgs#shellcheck -c ...` or `nix develop`)
- `bash -n packaging/steamos/*.sh`
- Full sandboxed dry-run & temp-HOME install -> verify directory tree -> uninstall -> verify clean removal!
- Write concise report to `docs/tasks/T09-report.md`.
