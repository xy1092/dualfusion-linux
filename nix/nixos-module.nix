{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.dualfusion;
  # Run before seat-late so logind can create the named user grant that
  # the daemon temporarily restricts. Ignore our own virtual Sony devices.
  rules = pkgs.writeTextDir "etc/udev/rules.d/70-dualfusion.rules" ''
    ACTION=="remove", GOTO="dualfusion_end"
    SUBSYSTEM=="misc", KERNEL=="uhid|uinput", GROUP:="dualfusion", MODE:="0660"
    SUBSYSTEM!="hidraw", GOTO="dualfusion_end"
    ATTRS{phys}=="dualfusion/*", GOTO="dualfusion_end"
    KERNELS=="000[35]:054C:0CE6.*|000[35]:054C:0DF2.*", GROUP:="dualfusion", MODE:="0660", TAG+="uaccess"
    LABEL="dualfusion_end"
  '';
in
{
  options.services.dualfusion = {
    enable = lib.mkEnableOption "DualFusion controller support";
    package = lib.mkOption {
      type = lib.types.package;
      default = pkgs.dualfusion or (import ./package.nix { inherit pkgs; }).default;
      defaultText = lib.literalExpression "pkgs.dualfusion";
      description = "Package containing dualfusiond, dualfusionctl and the restricted ACL helper.";
    };
    users = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      description = "Trusted local users allowed to read input events and inject virtual input.";
    };
    enableUsb1000Hz = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Request 1 ms USB joystick polling. Effective rate depends on the device and driver.";
    };
    enableHidHideAcl = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Install Sony HID access rules and a group-restricted per-user ACL helper.";
    };
    enableRtkit = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Enable RTKit and load the Linux controller and virtual input modules.";
    };
  };

  config = lib.mkIf cfg.enable {
    environment.systemPackages = [ cfg.package ];
    users.groups.dualfusion = { };
    users.groups.uinput = { };
    users.users = lib.genAttrs cfg.users (_: {
      extraGroups = [
        "dualfusion"
        "uinput"
        "input"
      ];
    });
    boot.kernelParams = lib.optional cfg.enableUsb1000Hz "usbhid.jspoll=1";
    boot.kernelModules = lib.optionals cfg.enableRtkit [
      "uhid"
      "uinput"
      "hid_playstation"
    ];
    security.rtkit.enable = lib.mkIf cfg.enableRtkit true;
    services.udev.packages = lib.optional cfg.enableHidHideAcl rules;
    security.wrappers.dualfusion-acl-helper = lib.mkIf cfg.enableHidHideAcl {
      source = "${cfg.package}/bin/dualfusion-acl-helper";
      owner = "root";
      group = "dualfusion";
      permissions = "0750";
      capabilities = "cap_fowner+ep";
    };
  };
}
