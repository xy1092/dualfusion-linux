{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.programs.dualflux;
  plugin = cfg.enable && cfg.enableInirPlugin;
  data = "${config.xdg.dataHome}/inir/plugins/dualflux";
  link = "${config.xdg.configHome}/quickshell/inir/modules/dualflux";
  inherit (import (pkgs.path + "/nixos/lib/utils.nix") { inherit lib pkgs config; })
    escapeSystemdExecArgs
    ;
  # Match the daemon's own stale-socket policy. Never unlink a replacement
  # instance, symlink, regular file or socket belonging to a different uid.
  cleanup = pkgs.writeText "dualflux-cleanup.py" ''
    import os, socket, stat
    path = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dualflux.sock")
    try:
        before = os.lstat(path)
        if stat.S_ISSOCK(before.st_mode) and before.st_uid == os.getuid():
            with socket.socket(socket.AF_UNIX) as client:
                client.settimeout(0.5)
                try:
                    client.connect(path)
                except ConnectionRefusedError:
                    if os.path.samestat(before, os.lstat(path)):
                        os.unlink(path)
    except FileNotFoundError:
        pass
  '';
in
{
  options.programs.dualflux = {
    enable = lib.mkEnableOption "the DualFlux user service";
    package = lib.mkOption {
      type = lib.types.package;
      default = pkgs.dualflux or (import ./package.nix { inherit pkgs; }).default;
      defaultText = lib.literalExpression "pkgs.dualflux";
      description = "DualFlux package with the selected frontends. Privileged helpers are enabled separately by services.dualflux on NixOS.";
    };
    enableInirPlugin = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Install the iNiR component and expose it to an existing Quickshell modules directory.";
    };
    enableOverlay = lib.mkOption {
      type = lib.types.bool;
      default = !cfg.enableInirPlugin;
      defaultText = lib.literalExpression "!config.programs.dualflux.enableInirPlugin";
      description = "Launch the standalone Gamescope/Wayland overlay.";
    };
    extraArgs = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "--mock" ];
      description = "Extra arguments to dualfluxd, one item per argument.";
    };
  };

  config = {
    home.packages = lib.optional cfg.enable cfg.package;
    xdg.dataFile."inir/plugins/dualflux" = lib.mkIf plugin {
      source = "${cfg.package}/share/dualflux/inir-plugin";
    };
    # Keep this step when disabled so switching to the standalone overlay
    # removes only our discovery link. Do not replace an existing module.
    home.activation.linkDualFluxInirPlugin = lib.hm.dag.entryAfter [ "linkGeneration" ] ''
      (
        link=${lib.escapeShellArg link}
        data=${lib.escapeShellArg data}
        legacy_link="${config.xdg.configHome}/quickshell/inir/modules/dualfusion"
        legacy_data="${config.xdg.dataHome}/inir/plugins/dualfusion"
        if [[ -L "$legacy_link" && "$(readlink -- "$legacy_link")" == "$legacy_data" && ! -e "$legacy_data" ]]; then
          run rm -- "$legacy_link"
        fi
        if [[ -L "$link" && "$(readlink -- "$link")" == "$data" ]]; then
          ${if plugin then ":" else ''run rm -- "$link"''}
        elif ${lib.boolToString plugin} && [[ -d "$(dirname -- "$link")" ]]; then
          if [[ -e "$link" || -L "$link" ]]; then
            echo "DualFlux: preserving existing iNiR module at $link" >&2
          else
            run ln -s -- "$data" "$link"
          fi
        fi
      )
    '';

    systemd.user.services = lib.mkIf cfg.enable {
      dualfluxd = {
        Unit = {
          Description = "DualFlux controller daemon";
          After = [
            "pipewire.service"
            "graphical-session.target"
          ];
        };
        Service = {
          Type = "exec";
          ExitType = "cgroup";
          KillMode = "mixed";
          TimeoutStopSec = 10;
          UMask = "0077";
          ExecStart = escapeSystemdExecArgs ([ "${cfg.package}/bin/dualfluxd" ] ++ cfg.extraArgs);
          ExecStopPost = lib.mkIf (
            !(lib.any (lib.hasPrefix "--socket") cfg.extraArgs)
          ) "-${pkgs.python3}/bin/python3 -I ${cleanup}";
          Restart = "on-failure";
          RestartSec = 3;
        };
        Install.WantedBy = [ "default.target" ];
      };

      dualflux-overlay = lib.mkIf cfg.enableOverlay {
        Unit = {
          Description = "DualFlux radial overlay";
          Wants = [ "dualfluxd.service" ];
          After = [ "dualfluxd.service" ];
          PartOf = [ "graphical-session.target" ];
        };
        Service = {
          ExecStart = "${cfg.package}/bin/dualflux-overlay --backend auto";
          Restart = "on-failure";
          RestartSec = 3;
        };
        Install.WantedBy = [ "graphical-session.target" ];
      };
    };
  };
}
