{ pkgs }:
let
  inherit (pkgs) lib rustPlatform;
  root = ../.;
  version = (builtins.fromTOML (builtins.readFile ../Cargo.toml)).workspace.package.version;

  # PipeWire's stock distribution includes graphical plugins and video stacks.
  # Build the client and its native protocol/SPA audio plugins from the same pin.
  client = pkgs.stdenv.mkDerivation {
    pname = "dualfusion-pipewire-client";
    inherit (pkgs.pipewire) version src;
    nativeBuildInputs = with pkgs; [
      meson
      ninja
      pkg-config
      python3
    ];
    mesonFlags = [
      "-Dauto_features=disabled"
      "-Dsession-managers=[]"
      "-Drlimits-install=false"
    ]
    ++ map (feature: "-D${feature}=disabled") [
      "dbus"
      "flatpak"
      "examples"
      "tests"
      "pipewire-jack"
      "pipewire-v4l2"
      "audiotestsrc"
      "videoconvert"
      "videotestsrc"
    ];
  };

  # Cargo vendors a whole workspace even with -p. Project the lockfile onto
  # the selected member graph, keeping upstream checksums and disambiguators.
  blocks = lib.splitString "[[package]]" (builtins.readFile ../Cargo.lock);
  entries = map (raw: (builtins.fromTOML raw) // { inherit raw; }) (builtins.tail blocks);
  byName = lib.groupBy (p: p.name) entries;
  resolve =
    dep:
    let
      fields = lib.splitString " " dep;
      choices = byName.${builtins.head fields};
    in
    if builtins.length fields == 1 then
      lib.head choices
    else
      lib.findFirst (
        p: p.version == builtins.elemAt fields 1
      ) (throw "Unknown dependency ${dep}") choices;
  rustPackage =
    pname: roots: extra:
    let
      node = p: {
        key = "${p.name} ${p.version}";
        inherit p;
      };
      graph = builtins.genericClosure {
        startSet = map (dep: node (resolve dep)) roots;
        operator = item: map (dep: node (resolve dep)) (item.p.dependencies or [ ]);
      };
      included = p: builtins.any (item: item.key == (node p).key) graph;
      selected = builtins.filter included entries;
      members = map (p: "crates/${p.name}") (builtins.filter (p: !(p ? source)) selected);
      lockFileContents = builtins.head blocks + lib.concatMapStrings (p: "[[package]]" + p.raw) selected;
      manifest = builtins.fromTOML (builtins.readFile ../Cargo.toml);
      cargoToml = (pkgs.formats.toml { }).generate "Cargo.toml" (
        lib.recursiveUpdate manifest { workspace.members = members; }
      );
    in
    rustPlatform.buildRustPackage (
      {
        inherit pname version;
        src = lib.fileset.toSource {
          inherit root;
          fileset = lib.fileset.unions (map (member: root + "/${member}") members);
        };
        cargoLock = { inherit lockFileContents; };
        postPatch = ''
          cp ${cargoToml} Cargo.toml
          # Cargo normalizes dependencies shared with the omitted members.
          install -m644 ${pkgs.writeText "Cargo.lock" lockFileContents} Cargo.lock
        '';
        strictDeps = true;
        meta.license = lib.licenses.mit;
      }
      // extra
    );

  # The capability wrappers must remain independent even with a custom argv[0].
  helpers = pkgs.pkgsStatic.stdenv.mkDerivation {
    pname = "dualfusion-helpers";
    inherit version;
    dontUnpack = true;
    buildPhase = ''
      for kind in acl poll priv; do
        case "$kind" in
          acl) flag=-DACL_ONLY ;;
          poll) flag=-DPOLL_ONLY ;;
          priv) flag= ;;
        esac
        $CC -Os -static -Wall -Wextra -Werror $flag \
          ${../packaging/helper/dualfusion-priv-helper.c} -o dualfusion-$kind-helper
      done
    '';
    installPhase = ''
      mkdir -p "$out"
      install -m755 dualfusion-*-helper "$out/"
    '';
  };

  daemon = rustPackage "dualfusion-daemon" [ "dualfusion-daemon" "dualfusion-cli" ] {
    nativeBuildInputs = [ pkgs.pkg-config ];
    buildInputs = [
      client
      pkgs.libopus
    ];
    postInstall = ''
      install -Dm755 ${helpers}/dualfusion-acl-helper "$out/bin/dualfusion-acl-helper"
      install -Dm755 ${helpers}/dualfusion-poll-helper "$out/libexec/dualfusion-poll-helper"
    '';
  };

  # x11rb and wayland-client use the Rust protocol implementations.
  overlay = rustPackage "dualfusion-overlay" [ "dualfusion-overlay" ] { };

  inir-plugin = pkgs.runCommand "dualfusion-inir-plugin-${version}" { } ''
    dest=$out/share/dualfusion/inir-plugin
    mkdir -p "$dest"
    cd ${../ui/inir-plugin}
    cp -r plugin.json *.qml components "$dest/"
  '';

  desktop-ui = pkgs.buildNpmPackage {
    pname = "dualfusion-desktop-ui";
    inherit version;
    src = lib.fileset.toSource {
      root = ../ui/desktop;
      fileset = lib.fileset.unions [
        ../ui/desktop/src
        ../ui/desktop/scripts
        ../ui/desktop/package.json
        ../ui/desktop/package-lock.json
        ../ui/desktop/tsconfig.json
        ../ui/desktop/rollup.config.mjs
      ];
    };
    npmDeps = pkgs.importNpmLock { npmRoot = ../ui/desktop; };
    npmConfigHook = pkgs.importNpmLock.npmConfigHook;
    preBuild = "npm run typecheck";
    installPhase = ''
      runHook preInstall
      install -Dm644 dist/index.html "$out/index.html"
      runHook postInstall
    '';
  };

  desktop = rustPackage "dualfusion-desktop" [ "dualfusion-desktop" ] {
    nativeBuildInputs = [
      pkgs.pkg-config
      pkgs.wrapGAppsHook3
    ];
    buildInputs = [
      pkgs.gtk3
      pkgs.gtk-layer-shell
      pkgs.webkitgtk_4_1
      pkgs.libsoup_3
      pkgs.glib-networking
    ];
    DUALFUSION_DESKTOP_HTML = "${desktop-ui}/index.html";
    postInstall = ''
      install -Dm644 ${../packaging/desktop/dualfusion-desktop.desktop} \
        "$out/share/applications/dualfusion-desktop.desktop"
      install -Dm644 ${../packaging/desktop/dualfusion.svg} \
        "$out/share/icons/hicolor/scalable/apps/dualfusion.svg"
    '';
    meta.mainProgram = "dualfusion-desktop";
  };

  steamos-decky = pkgs.buildNpmPackage {
    pname = "dualfusion-steamos-decky";
    inherit version;
    src = lib.fileset.toSource {
      root = ../ui/steamos-decky;
      fileset = lib.fileset.unions [
        ../ui/steamos-decky/src
        ../ui/steamos-decky/tests/check-bundle.mjs
        ../ui/steamos-decky/main.py
        ../ui/steamos-decky/plugin.json
        ../ui/steamos-decky/package.json
        ../ui/steamos-decky/package-lock.json
        ../ui/steamos-decky/tsconfig.json
        ../ui/steamos-decky/rollup.config.mjs
      ];
    };
    npmDeps = pkgs.importNpmLock { npmRoot = ../ui/steamos-decky; };
    npmConfigHook = pkgs.importNpmLock.npmConfigHook;
    # Ship the original portable installer shebangs, not Nix store paths.
    dontPatchShebangs = true;
    preBuild = "npm run typecheck";
    postBuild = "npm test";
    installPhase = ''
      runHook preInstall
      dest=$out/share/dualfusion/steamos
      mkdir -p "$dest/decky/dist"
      cp main.py plugin.json package.json "$dest/decky/"
      cp dist/index.js "$dest/decky/dist/"
      cp -r ${../packaging/steamos/systemd} "$dest/systemd"
      cp -r ${../packaging/steamos/systemd-system} "$dest/systemd-system"
      cp -r ${../packaging/steamos/wireplumber} "$dest/wireplumber"
      mkdir -p "$dest/kmod"
      cp ${../packaging/kmod/dualfusion_usb_oc.c} ${../packaging/kmod/Makefile} "$dest/kmod/"
      for name in 70-dualfusion.rules common.sh install-steamos.sh install-oc-kmod.sh uninstall-steamos.sh; do
        cp "${../packaging/steamos}/$name" "$dest/$name"
      done
      cp ${../packaging/steamos/STEAMOS-INSTALL.md} "$dest/STEAMOS-INSTALL.md"
      runHook postInstall
    '';
  };

  dualfusion = pkgs.symlinkJoin {
    name = "dualfusion-${version}";
    paths = [
      daemon
      overlay
      inir-plugin
      steamos-decky
    ];
    # Match the extracted SteamOS bundle layout for inspection and dry-runs.
    # The Nix binaries themselves are not a portable SteamOS release.
    postBuild = ''
      dest="$out/share/dualfusion/steamos/bin"
      mkdir -p "$dest"
      for tool in dualfusiond dualfusionctl dualfusion-overlay; do
        ln -s "../../../../bin/$tool" "$dest/$tool"
      done
      ln -s ${helpers}/dualfusion-priv-helper "$dest/dualfusion-priv-helper"
    '';
    meta.mainProgram = "dualfusiond";
  };
in
{
  inherit
    daemon
    overlay
    inir-plugin
    desktop-ui
    desktop
    steamos-decky
    dualfusion
    ;
  default = dualfusion;
}
