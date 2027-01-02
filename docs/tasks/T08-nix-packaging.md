# Task T08: NixOS Flake Packaging (`nix/`) & Full NixOS / Home Manager Modules

## Objective

Complete the declarative NixOS & Home Manager integration in `flake.nix` and `nix/` so the user can drop `dualflux` straight into `/etc/nixos/flake.nix` as a single flake input and enable the entire stack with one option (`services.dualflux.enable = true` + Home Manager module).

## Owned Files

- `flake.nix`
- `nix/package.nix`
- `nix/nixos-module.nix`
- `nix/hm-module.nix`
- `docs/tasks/T08-report.md`

Do NOT modify `/etc/nixos` directly.

## Technical Requirements

### 1. `nix/package.nix` (Strict Core/UI Package Split)
Expose granular packages in `flake.nix` so headless users can install the driver/engine layer with zero GUI dependencies, while desktop/SteamOS users can compose frontends cleanly:
- `packages.daemon`: builds `dualfluxd` + `dualfluxctl` (+ minimal whitelisted `dualflux-acl-helper` script/bin) with ONLY headless system deps (`libopus`, `pipewire`, `udev`, `pkg-config`, `clang`) — **zero Wayland/X11/Qt/Node dependencies**.
- `packages.overlay`: builds `dualflux-overlay` (Gamescope X11 + Wayland layer-shell standalone radial wheel).
- `packages.inir-plugin`: packages `ui/inir-plugin/` cleanly into `share/dualflux/inir-plugin/`.
- `packages.steamos-decky`: packages `ui/steamos-decky/` + `packaging/steamos/` into `share/dualflux/steamos/`.
- `packages.dualflux` / `packages.default`: unified `symlinkJoin` bundle combining `daemon`, `overlay`, `inir-plugin`, and `steamos-decky` (`bin/{dualfluxd,dualfluxctl,dualflux-overlay,dualflux-acl-helper}` + `share/dualflux/{inir-plugin,steamos}`).

### 2. `nix/nixos-module.nix` (`nixosModules.default` / `services.dualflux`)
Options:
- `services.dualflux.enable` (bool)
- `services.dualflux.package` (default `pkgs.dualflux`)
- `services.dualflux.users` (list of usernames added to `dualflux`, `uinput`, `input` groups)
- `services.dualflux.enableUsb1000Hz` (bool, default `true`: adds `usbhid.jspoll=1` kernel param cleanly without breaking Secure Boot!)
- `services.dualflux.enableHidHideAcl` (bool, default `true`: installs udev rules granting `dualflux` group `0660` on DualSense `054c:0ce6` / Edge `054c:0df2` `hidraw` nodes + `/dev/uhid` + `/dev/uinput`, plus a minimal hardened `dualflux-acl-helper` or systemd socket-activated ACL helper for dynamic direct<->virtual switching!)
- `services.dualflux.enableRtkit` (bool, default `true`: ensures `security.rtkit.enable = true` and `boot.kernelModules = [ "uhid" "uinput" "hid_playstation" ]`).
- Ensure the module evaluates cleanly with `lib.nixosSystem` (add a flake check verifying NixOS module evaluation!).

### 3. `nix/hm-module.nix` (`homeManagerModules.default` / `programs.dualflux`)
Options:
- `programs.dualflux.enable` (bool)
- `programs.dualflux.package`
- `programs.dualflux.enableInirPlugin` (bool, default `true`): installs the `dualflux` plugin via `xdg.dataFile."inir/plugins/dualflux".source = "${cfg.package}/share/dualflux/inir-plugin"` AND a `home.activation.linkDualFluxInirPlugin` DAG step (`entryAfter [ "linkGeneration" ]`) that symlinks `$HOME/.local/share/inir/plugins/dualflux` -> `$HOME/.config/quickshell/inir/modules/dualflux` when `$HOME/.config/quickshell/inir/modules` exists (matching the exact iNiR local plugin discovery mechanism!).
- `programs.dualflux.enableOverlay` (bool, default `false` when iNiR plugin is enabled, `true` otherwise: starts `dualflux-overlay` systemd user service)
- `programs.dualflux.extraArgs` (list of strings)
- Installs `systemd.user.services.dualfluxd` (`After = [ "pipewire.service" "graphical-session.target" ]`, `Restart = "on-failure"`, `ExecStopPost` safety cleanup).

## Verification Commands (All Must Pass)

```bash
nix fmt -- --check || nix develop -c nixfmt --check flake.nix nix/*.nix
nix flake check --no-build
nix build .#default
```

## Definition of Done
- `nix build .#default` succeeds and produces `result/bin/{dualfluxd,dualfluxctl,dualflux-overlay}` + `result/share/dualflux/...`.
- `nix flake check` passes (including NixOS module eval check).
- Write concise report to `docs/tasks/T08-report.md` including the exact snippet for wiring into `/etc/nixos/flake.nix`.
