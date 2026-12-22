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

  # Keep the unprivileged binary off PATH. Only the NixOS wrapper grants
  # DAC override; neither the caller nor the environment supplies any path.
  pollSource = pkgs.writeText "dualfusion-poll-helper.c" ''
    #define _GNU_SOURCE
    #include <dirent.h>
    #include <errno.h>
    #include <fcntl.h>
    #include <stdio.h>
    #include <stdlib.h>
    #include <string.h>
    #include <sys/vfs.h>
    #include <unistd.h>

    #define DEVICES "/sys/bus/usb/devices"
    #define DRIVER "/sys/bus/usb/drivers/usbhid"
    #define JSPOLL "/sys/module/usbhid/parameters/jspoll"

    static int sysfs(int fd) {
        struct statfs st;
        return fd >= 0 && !fstatfs(fd, &st) && st.f_type == 0x62656572; /* SYSFS_MAGIC */
    }

    static int put(int dir, const char *file, const char *value) {
        int fd = openat(dir, file, O_WRONLY | O_NOFOLLOW | O_CLOEXEC);
        if (fd < 0) return -1;
        size_t n = strlen(value);
        int ok = sysfs(fd) && write(fd, value, n) == (ssize_t)n;
        return close(fd) || !ok ? -1 : 0;
    }

    static int matches(int dir, const char *attr, const char *expected) {
        char buf[8];
        int fd = openat(dir, attr, O_RDONLY | O_NOFOLLOW | O_CLOEXEC);
        if (fd < 0) return 0;
        ssize_t n = read(fd, buf, sizeof buf);
        close(fd);
        return n == (ssize_t)strlen(expected) && !memcmp(buf, expected, n);
    }

    static int sony(int iface) {
        return sysfs(iface) && matches(iface, "bInterfaceClass", "03\n") &&
            matches(iface, "../idVendor", "054c\n") &&
            (matches(iface, "../idProduct", "0ce6\n") ||
             matches(iface, "../idProduct", "0df2\n"));
    }

    static int rebind(int driver, int iface, const char *name) {
        if (!sony(iface)) return 0;
        if (faccessat(driver, name, F_OK, 0) == 0) {
            if (put(driver, "unbind", name)) return -1;
        } else if (faccessat(iface, "driver", F_OK, 0) == 0) {
            return 0; /* Never take over another driver's interface. */
        }
        /* A previous bind may have failed. Recheck the pinned device. */
        return !sony(iface) || put(driver, "bind", name);
    }

    int main(int argc, char **argv) {
        if (argc != 2 || (strcmp(argv[1], "1") && strcmp(argv[1], "0"))) return 2;
        int driver = open(DRIVER, O_DIRECTORY | O_RDONLY | O_CLOEXEC | O_NOFOLLOW);
        if (!sysfs(driver)) return 1;

        /* Unlike the driver directory, the USB bus also lists unbound interfaces. */
        DIR *devices = opendir(DEVICES);
        if (!devices || !sysfs(dirfd(devices)) || put(AT_FDCWD, JSPOLL, argv[1])) return 1;
        int failed = 0;
        struct dirent *entry;
        while ((entry = readdir(devices))) {
            const char *name = entry->d_name;
            if (!strchr(name, ':') || strspn(name, "0123456789-.:") != strlen(name)) continue;
            int iface = openat(dirfd(devices), name, O_DIRECTORY | O_RDONLY | O_CLOEXEC);
            if (iface < 0) {
                if (errno != ENOENT) failed = 1;
                continue;
            }
            if (rebind(driver, iface, name) && !faccessat(dirfd(devices), name, F_OK, 0)) {
                fputs("DualFusion: USB rebind failed; retry or reconnect the controller.\n", stderr);
                failed = 1;
            }
            close(iface);
        }
        closedir(devices);
        close(driver);
        return failed;
    }
  '';
  pollHelper = pkgs.pkgsStatic.stdenv.mkDerivation {
    pname = "dualfusion-poll-helper";
    inherit version;
    dontUnpack = true;
    buildPhase = ''
      $CC -Os -static -Wall -Wextra -Werror ${pollSource} -o dualfusion-poll-helper
    '';
    installPhase = ''
      install -Dm755 dualfusion-poll-helper "$out/libexec/dualfusion-poll-helper"
    '';
  };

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
      mkdir -p "$out/libexec/acl"
      cp ${pollHelper}/libexec/dualfusion-poll-helper "$out/libexec/"
      cat > "$out/libexec/acl/setfacl" <<'EOF'
      #!${pkgs.runtimeShell}
      if [[ -x /run/wrappers/bin/dualfusion-acl-helper ]]; then
        exec /run/wrappers/bin/dualfusion-acl-helper "$@"
      fi
      exec ${lib.getExe' pkgs.acl "setfacl"} "$@"
      EOF
      chmod +x "$out/libexec/acl/setfacl"
      wrapProgram "$out/bin/dualfusiond" \
        --prefix PATH : "$out/libexec/acl:${lib.makeBinPath [ pkgs.acl ]}"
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
