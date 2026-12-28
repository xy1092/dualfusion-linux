{
  description = "DualFusion Linux controller daemon, frontends and modules";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      packages = import ./nix/package.nix { inherit pkgs; };
      nixosModule = import ./nix/nixos-module.nix;
      testSystem = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          nixosModule
          {
            system.stateVersion = "26.11";
            boot.isContainer = true;
            users.users.player.isNormalUser = true;
            services.dualfusion = {
              enable = true;
              users = [ "player" ];
            };
          }
        ];
      };
    in
    {
      formatter.${system} = pkgs.nixfmt;
      packages.${system} = packages;
      nixosModules.default = nixosModule;
      homeManagerModules.default = import ./nix/hm-module.nix;
      checks.${system} = {
        inherit (packages)
          daemon
          overlay
          inir-plugin
          steamos-decky
          ;
        nixos-module =
          let
            cfg = testSystem.config;
          in
          assert builtins.elem "usbhid.jspoll=1" cfg.boot.kernelParams;
          assert pkgs.lib.all (m: builtins.elem m cfg.boot.kernelModules) [
            "uhid"
            "uinput"
            "hid_playstation"
          ];
          assert pkgs.lib.all (g: builtins.elem g cfg.users.users.player.extraGroups) [
            "input"
            "uinput"
            "dualfusion"
          ];
          assert cfg.security.rtkit.enable;
          assert cfg.security.wrappers.dualfusion-acl-helper.group == "dualfusion";
          assert cfg.services.dualfusion.package.outPath == packages.default.outPath;
          # Force all module assertions without building a NixOS system.
          builtins.seq cfg.system.build.toplevel.drvPath (
            pkgs.runCommand "dualfusion-nixos-eval" { } "touch $out"
          );
        headless = pkgs.runCommand "dualfusion-headless" { } ''
          if grep -Ei -- '-(wayland|libx11|libxcb|qt[56]?-|qtbase|nodejs|npm-)' \
            ${pkgs.closureInfo { rootPaths = [ packages.daemon ]; }}/store-paths; then
            echo "Unexpected graphical or Node runtime in daemon closure" >&2
            exit 1
          fi
          touch "$out"
        '';
        layout = pkgs.runCommand "dualfusion-layout" { } ''
          cd ${packages.default}
          for tool in dualfusiond dualfusionctl dualfusion-overlay dualfusion-acl-helper; do
            test -x bin/$tool
          done
          if bin/dualfusion-acl-helper -n -m u:0:--- -- /proc/self/fd/1; then exit 1; fi
          cd share/dualfusion
          test -s inir-plugin/Panel.qml
          test -s inir-plugin/plugin.json
          test -s steamos/decky/main.py
          test -s steamos/decky/dist/index.js
          test -x steamos/install-steamos.sh
          test -x steamos/bin/dualfusion-overlay
          test -s steamos/systemd/dualfusiond.service
          touch "$out"
        '';
      };
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          rustc
          cargo
          clippy
          rustfmt
          pkg-config
          clang
          pipewire
          libopus
          udev
          libxkbcommon
          wayland
          gtk3
          gtk-layer-shell
          webkitgtk_4_1
          libsoup_3
          dbus
          nodejs
          pnpm
          nixfmt
        ];
      };
    };
}
