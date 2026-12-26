{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.dualfusion;
  useUsbOc = cfg.enableUsb1000Hz || cfg.enableRuntimeOverclockHelper;
  kernelPackages = config.boot.kernelPackages;
  kernel = kernelPackages.kernel;
  usbOc = pkgs.stdenv.mkDerivation {
    pname = "dualfusion-usb-oc";
    version = kernel.modDirVersion;
    src = ../packaging/kmod;
    nativeBuildInputs = kernel.moduleBuildDependencies;
    makeFlags =
      (kernelPackages.kernelModuleMakeFlags or kernel.commonMakeFlags)
      ++ [
        "-C"
        "${kernel.dev}/lib/modules/${kernel.modDirVersion}/build"
      ];
    preBuild = ''
      makeFlagsArray+=("M=$PWD" "INSTALL_MOD_PATH=$out")
    '';
    buildFlags = [ "modules" ];
    installTargets = [ "modules_install" ];
    meta.license = lib.licenses.gpl2Only;
  };
  # Run before seat-late so logind can create the named user grant that
  # the daemon temporarily restricts. Ignore our own virtual Sony devices.
  rules = pkgs.writeTextDir "etc/udev/rules.d/70-dualfusion.rules" ''
    ACTION=="remove", GOTO="dualfusion_end"
    SUBSYSTEM=="misc", KERNEL=="uhid|uinput", GROUP:="dualfusion", MODE:="0660"
    SUBSYSTEM!="hidraw", GOTO="dualfusion_end"
    KERNELS=="0005:045E:0B13.*", GROUP:="dualfusion", MODE:="0660", TAG+="uaccess"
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
      description = "Package containing dualfusiond, dualfusionctl and the ACL and USB polling helpers.";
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
      description = "Allow the dualfusion group to use the per-user ACL lease and Sony HID rebind helper.";
    };
    enableRuntimeOverclockHelper = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = ''
        Allow the dualfusion group to change DualSense HID scheduling and
        the global usbhid joystick polling interval at runtime, then rebind
        connected DualSense and Edge HID interfaces.
        Independent of the boot-time enableUsb1000Hz setting.
      '';
    };
    enableRtkit = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Enable RTKit for real-time scheduling.";
    };
    preventAudioHijack = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Lower WirePlumber priority of DualSense/Edge USB audio nodes so plugging in the controller does not hijack default speakers or microphone.";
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
    boot.extraModulePackages = lib.optional useUsbOc usbOc;
    boot.extraModprobeConfig = lib.mkIf useUsbOc ''
      options dualfusion_usb_oc overclock=${if cfg.enableUsb1000Hz then "1" else "0"}
    '';
    boot.kernelModules = [
      "uhid"
      "uinput"
      "hid_playstation"
    ]
    ++ lib.optional useUsbOc "dualfusion_usb_oc";
    security.rtkit.enable = lib.mkIf cfg.enableRtkit true;
    environment.etc."wireplumber/wireplumber.conf.d/51-dualfusion-dualsense-audio.conf" =
      lib.mkIf cfg.preventAudioHijack
        {
          source = ../packaging/steamos/wireplumber/51-dualfusion-dualsense-audio.conf;
        };
    services.udev.packages = [ rules ];
    security.wrappers.dualfusion-poll-helper = lib.mkIf cfg.enableRuntimeOverclockHelper {
      source = "${cfg.package}/libexec/dualfusion-poll-helper";
      owner = "root";
      group = "dualfusion";
      permissions = "u+rx,g+x,o=";
      capabilities = "cap_dac_override+ep";
    };
    security.wrappers.dualfusion-acl-helper = lib.mkIf cfg.enableHidHideAcl {
      source = "${cfg.package}/bin/dualfusion-acl-helper";
      owner = "root";
      group = "dualfusion";
      permissions = "0750";
      capabilities = "cap_fowner,cap_dac_override+ep";
    };
  };
}
