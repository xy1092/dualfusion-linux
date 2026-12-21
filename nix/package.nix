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

  # Only this native executable receives CAP_FOWNER, via the NixOS wrapper.
  # Implement precisely the two forms in linux/hidhide.rs. fd 1 is the
  # daemon's pinned device, not a path chosen by the caller.
  aclSource = pkgs.writeText "dualfusion-acl-helper.c" ''
    #include <acl/libacl.h>
    #include <fcntl.h>
    #include <linux/hidraw.h>
    #include <stdio.h>
    #include <string.h>
    #include <sys/ioctl.h>
    #include <sys/stat.h>
    #include <sys/sysmacros.h>
    #include <unistd.h>

    static int controller(void) {
        struct stat st;
        struct hidraw_devinfo info;
        char path[128], subsystem[128] = {0};
        if (fstat(1, &st) || !S_ISCHR(st.st_mode) ||
            (fcntl(1, F_GETFL) & O_ACCMODE) != O_RDWR) return 0;
        snprintf(path, sizeof path, "/sys/dev/char/%u:%u/subsystem",
                 major(st.st_rdev), minor(st.st_rdev));
        if (readlink(path, subsystem, sizeof subsystem - 1) <= 0) return 0;
        char phys[128] = {0};
        if (ioctl(1, HIDIOCGRAWPHYS(sizeof phys), phys) < 0 ||
            !strncmp(phys, "dualfusion/", sizeof("dualfusion/") - 1)) return 0;
        char *base = strrchr(subsystem, '/');
        return base && !strcmp(base, "/hidraw") && ioctl(1, HIDIOCGRAWINFO, &info) >= 0 &&
            (info.bustype == 3 || info.bustype == 5) && info.vendor == 0x054c &&
            (info.product == 0x0ce6 || info.product == 0x0df2);
    }

    int main(int argc, char **argv) {
        if (argc != 6 || strcmp(argv[1], "-n") || strcmp(argv[4], "--") ||
            strcmp(argv[5], "/proc/self/fd/1") || !controller()) return 2;
        uid_t uid = getuid();
        char expected[48], input[48];
        int restore = !strcmp(argv[2], "-M") && !strcmp(argv[3], "-");
        if (restore) {
            snprintf(expected, sizeof expected, "user:%u:rw-", uid);
            // EOF from the lease pipe is the recovery signal, even on crash.
            size_t n = fread(input, 1, sizeof input, stdin);
            if (!feof(stdin) || ferror(stdin) || n != strlen(expected) ||
                memcmp(input, expected, n)) return 2;
        } else {
            snprintf(expected, sizeof expected, "u:%u:---", uid);
            if (strcmp(argv[2], "-m") || strcmp(argv[3], expected)) return 2;
        }

        acl_t acl = acl_get_fd(1);
        if (!acl) return 1;
        acl_entry_t e;
        int rc = 1;
        for (int i = ACL_FIRST_ENTRY; acl_get_entry(acl, i, &e) == 1; i = ACL_NEXT_ENTRY) {
            acl_tag_t tag;
            if (acl_get_tag_type(e, &tag) || tag != ACL_USER) continue;
            uid_t *id = acl_get_qualifier(e);
            if (!id) break;
            int mine = *id == uid;
            acl_free(id);
            if (!mine) continue;
            // Never create a grant, change the mask, or widen a partial grant.
            acl_permset_t perms;
            if (acl_get_permset(e, &perms) || acl_get_perm(perms, ACL_EXECUTE) != 0 ||
                acl_get_perm(perms, ACL_READ) != !restore ||
                acl_get_perm(perms, ACL_WRITE) != !restore) break;
            if (acl_clear_perms(perms)) break;
            if (restore && (acl_add_perm(perms, ACL_READ) || acl_add_perm(perms, ACL_WRITE))) break;
            rc = acl_set_permset(e, perms) || acl_valid(acl) || acl_set_fd(1, acl);
            break;
        }
        acl_free(acl);
        return rc;
    }
  '';

  daemon = rustPackage "dualfusion-daemon" [ "dualfusion-daemon" "dualfusion-cli" ] {
    nativeBuildInputs = with pkgs; [
      pkg-config
      makeWrapper
    ];
    buildInputs = [
      client
      pkgs.libopus
      pkgs.acl
    ];
    postInstall = ''
      $CC -O2 -Wall -Wextra -Werror ${aclSource} -lacl -o "$out/bin/dualfusion-acl-helper"
      mkdir -p "$out/libexec"
      cat > "$out/libexec/setfacl" <<'EOF'
      #!${pkgs.runtimeShell}
      if [[ -x /run/wrappers/bin/dualfusion-acl-helper ]]; then
        exec /run/wrappers/bin/dualfusion-acl-helper "$@"
      fi
      exec ${lib.getExe' pkgs.acl "setfacl"} "$@"
      EOF
      chmod +x "$out/libexec/setfacl"
      wrapProgram "$out/bin/dualfusiond" \
        --prefix PATH : "$out/libexec:${lib.makeBinPath [ pkgs.acl ]}"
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
      for name in 70-dualfusion.rules common.sh install-steamos.sh uninstall-steamos.sh; do
        cp "${../packaging/steamos}/$name" "$dest/$name"
      done
      cp ${../docs/STEAMOS-INSTALL.md} "$dest/STEAMOS-INSTALL.md"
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
      ln -s ../../../bin "$out/share/dualfusion/steamos/bin"
    '';
    meta.mainProgram = "dualfusiond";
  };
in
{
  inherit
    daemon
    overlay
    inir-plugin
    steamos-decky
    dualfusion
    ;
  default = dualfusion;
}
