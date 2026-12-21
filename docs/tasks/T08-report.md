# T08 — NixOS / Home Manager packaging

## Delivered

- `flake.nix:31–85` exports the six x86_64-linux packages, both modules and checks. `dualfusion` and `default` resolve to the same symlink join.
- `nix/package.nix:9–90,168–195` builds a minimal PipeWire client and separate Cargo workspaces from the dependency graph in the existing lockfile. This excludes even vendored Wayland/X11 crates from the daemon. The development shell still contains frontend tools. No Rust changes.
- `nix/package.nix:95–165`, `nix/nixos-module.nix:9–76`: only the group-restricted native helper gets CAP_FOWNER via the NixOS wrapper. It accepts the daemon's two exact ACL forms on the inherited read/write hidraw descriptor, validates USB/BT and Sony IDs, and changes only an existing caller entry between rw- and ---. No unrestricted privileged setfacl. The existing lease pipe signals restoration on EOF.
- `nix/hm-module.nix:35–125`: Home Manager installs the user daemon, escapes extra arguments, links iNiR after linkGeneration and defaults to the standalone overlay only when iNiR is off. A custom socket disables default-socket cleanup.
- `nix/package.nix:197–266`: QML runtime, lockfile-built Decky bundle, systemd units, rules and installers. The combined output has `share/dualfusion/inir-plugin/Panel.qml` and `share/dualfusion/steamos/decky/dist/index.js`. Nix-linked binaries are **not** portable SteamOS releases.

## Flake wiring

Merge into an existing NixOS configuration with Home Manager. Replace `gaming`, `alice` and the local import; keep your existing nixpkgs and Home Manager inputs, user definition and state versions. The example assumes the existing host is x86_64-linux. See [the installation guide](../NIXOS-INSTALL.md) for USB polling and ACL tradeoffs.

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
    home-manager = {
      url = "github:nix-community/home-manager/release-26.11";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    dualfusion-linux = {
      url = "github:xy1092/dualfusion-linux";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, home-manager, dualfusion-linux, ... }:
    let
      system = "x86_64-linux";
      package = dualfusion-linux.packages.${system}.default;
    in {
      nixosConfigurations.gaming = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          ./configuration.nix
          dualfusion-linux.nixosModules.default
          home-manager.nixosModules.home-manager
          {
            services.dualfusion = {
              enable = true;
              inherit package;
              users = [ "alice" ];
              enableUsb1000Hz = true;
              enableHidHideAcl = true;
              enableRtkit = true;
            };
            home-manager.users.alice = {
              imports = [ dualfusion-linux.homeManagerModules.default ];
              programs.dualfusion = {
                enable = true;
                inherit package;
                enableInirPlugin = true;
                enableOverlay = false;
                extraArgs = [ ];
              };
            };
          }
        ];
      };
    };
}
```

For headless use select `dualfusion-linux.packages.${system}.daemon` for both modules and turn off **both** frontend options. For the standalone wheel, disable iNiR and set `enableOverlay = true`.

## Verification

Ran `nix develop -c nixfmt --check flake.nix nix/*.nix`, then the following checks and builds. Inspected `nix-store -qR` for the daemon derivation and its output, matching Wayland, X11, Qt, Node and related GUI packages. Results:

```text
PASS nixfmt --check
PASS flake check --no-build
PASS nix build .#daemon
PASS nix build .#overlay
PASS nix build .#inir-plugin
PASS nix build .#steamos-decky
PASS nix build .#default
PASS flake check
drvPath paths 1462 GUI / Node matches []
installed paths 12 GUI / Node matches []
result/bin ['dualfusion-acl-helper', 'dualfusion-overlay', 'dualfusionctl', 'dualfusiond']
result/share/dualfusion ['inir-plugin', 'steamos']
```

Build logs: daemon workspace 102 passed, overlay workspace 19 passed (shared IPC tests overlap; do not sum). Decky typechecking and ESM smoke tests passed. Packaged mock daemon/CLI mode switching, overlay PNG rendering, invalid helper calls and the installer dry-run were exercised.

Nix warned about a dirty tree and the nonstandard `homeManagerModules` output. Separately evaluated [Home Manager release-26.11](https://github.com/nix-community/home-manager/tree/9119e111003c5f7bacaf5c51e554f93d8c32f1f1) with the pinned nixpkgs: integrated NixOS/HM, iNiR, standalone overlay and disabled cases passed. Ran the activation step in temporary directories (missing parent, repeat, disable, preserve existing module) and ExecStopPost against missing, live, stale and regular paths. Verified disabled NixOS options and checked the generated rule with `udevadm verify --resolve-names=never`.

No host switch, live user-service activation, privileged ACL changes, real controller, RTKit scheduling or USB rate measurements. Module evaluation is not a system deployment.
