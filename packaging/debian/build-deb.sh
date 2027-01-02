#!/usr/bin/env bash
set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
repo_root=$(cd -- "$script_dir/../.." && pwd)

bin_dir="$repo_root/target/release"
out_dir="$repo_root/packaging/debian/dist"
version=""

usage() {
    cat <<'EOF'
Usage: build-deb.sh [--bin-dir DIR] [--out-dir DIR] [--version VER]

Assembles reproducible Debian / Ubuntu .deb packages:
  - dualflux-ubuntu-debian-amd64.deb (+ .sha256)
  - dualflux-usb-oc-dkms-all.deb     (+ .sha256)
EOF
}

die() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

while (($#)); do
    case "$1" in
        --bin-dir) shift; (($#)) || die "Missing value for --bin-dir"; bin_dir=$1 ;;
        --out-dir) shift; (($#)) || die "Missing value for --out-dir"; out_dir=$1 ;;
        --version) shift; (($#)) || die "Missing value for --version"; version=$1 ;;
        -h|--help) usage; exit 0 ;;
        *) die "Unknown option: $1" ;;
    esac
    shift
done

if [[ -z $version ]]; then
    version=$(sed -nE 's/^version[[:space:]]*=[[:space:]]*"([^"]+)"/\1/p' "$repo_root/Cargo.toml" | head -n1)
fi
[[ -n $version ]] || die "Unable to determine workspace version from Cargo.toml"
version=${version#v}

for tool in dpkg-deb readelf sha256sum install sed; do
    command -v "$tool" >/dev/null || die "Missing required build tool: $tool"
done

binaries=(
    dualfluxd
    dualfluxctl
    dualflux-overlay
    dualflux-desktop
    dualflux-flyout
    dualflux-priv-helper
)

for b in "${binaries[@]}"; do
    [[ -x "$bin_dir/$b" ]] || die "Missing prebuilt binary: $bin_dir/$b"
    elf=$(LC_ALL=C readelf -h -l -d -- "$bin_dir/$b") || die "Not ELF: $b"
    [[ $elf == *'Advanced Micro Devices X86-64'* && $elf == *'ELF64'* ]] || die "Not x86_64 ELF: $b"
    [[ $elf != *'/nix/store/'* ]] || die "$b references /nix/store; build on Ubuntu/Debian"
done

mkdir -p -- "$out_dir"
work=$(mktemp -d "${TMPDIR:-/tmp}/dualflux-deb.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT

# ============================================================
# 1. Main Desktop + Daemon Package (dualflux-ubuntu-debian-amd64.deb)
# ============================================================
pkg="$work/dualflux"
mkdir -p -- "$pkg/DEBIAN"

for b in dualfluxd dualfluxctl dualflux-overlay dualflux-desktop dualflux-flyout; do
    install -Dm755 -- "$bin_dir/$b" "$pkg/usr/bin/$b"
done
install -Dm755 -- "$bin_dir/dualflux-priv-helper" "$pkg/var/lib/dualflux/bin/dualflux-priv-helper"

install -Dm644 -- "$repo_root/packaging/steamos/70-dualflux.rules" \
    "$pkg/usr/lib/udev/rules.d/70-dualflux.rules"
install -Dm644 -- "$repo_root/packaging/steamos/wireplumber/51-dualflux-dualsense-audio.conf" \
    "$pkg/etc/wireplumber/wireplumber.conf.d/51-dualflux-dualsense-audio.conf"
install -Dm644 -- "$repo_root/packaging/steamos/systemd-system/dualflux-priv.socket" \
    "$pkg/usr/lib/systemd/system/dualflux-priv.socket"
install -Dm644 -- "$repo_root/packaging/steamos/systemd-system/dualflux-priv@.service" \
    "$pkg/usr/lib/systemd/system/dualflux-priv@.service"

sed 's|%h/.local/bin/|/usr/bin/|g' "$repo_root/packaging/steamos/systemd/dualfluxd.service" \
    | install -Dm644 /dev/stdin "$pkg/usr/lib/systemd/user/dualfluxd.service"
sed 's|%h/.local/bin/|/usr/bin/|g' "$repo_root/packaging/steamos/systemd/dualflux-overlay.service" \
    | install -Dm644 /dev/stdin "$pkg/usr/lib/systemd/user/dualflux-overlay.service"
sed 's|%h/.local/bin/|/usr/bin/|g' "$repo_root/packaging/desktop/dualflux-desktop.service" \
    | install -Dm644 /dev/stdin "$pkg/usr/lib/systemd/user/dualflux-desktop.service"

install -Dm644 -- "$repo_root/packaging/desktop/dualflux-desktop.desktop" \
    "$pkg/usr/share/applications/dualflux-desktop.desktop"
install -Dm644 -- "$repo_root/packaging/desktop/dualflux.svg" \
    "$pkg/usr/share/icons/hicolor/scalable/apps/dualflux.svg"
install -Dm644 -- "$repo_root/LICENSE" \
    "$pkg/usr/share/doc/dualflux/copyright"

installed_kb=$(du -sk "$pkg" | awk '{print $1}')

cat > "$pkg/DEBIAN/conffiles" <<'EOF'
/etc/wireplumber/wireplumber.conf.d/51-dualflux-dualsense-audio.conf
EOF

cat > "$pkg/DEBIAN/control" <<EOF
Package: dualflux
Version: ${version}
Section: utils
Priority: optional
Architecture: amd64
Installed-Size: ${installed_kb}
Maintainer: xy1092 <https://github.com/xy1092/dualflux>
Homepage: https://github.com/xy1092/dualflux
Depends: libc6 (>= 2.38), libgtk-4-1, libpipewire-0.3-0t64 | libpipewire-0.3-0, libopus0, libudev1
Recommends: libgtk4-layer-shell0, pipewire, wireplumber
Suggests: dualflux-usb-oc-dkms
Description: DualSense / Edge protocol fusion daemon, 4ch HD haptics, adaptive triggers & GTK 4 flyout
 Multi-protocol DualSense & DualSense Edge companion for Linux desktops.
 Includes the dualfluxd daemon, CLI, GTK 4 + Cairo flyout, 760px transparent
 radial HUD, system tray, udev & WirePlumber rules, and least-privilege helper.
EOF

cat > "$pkg/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "configure" ]; then
    if command -v udevadm >/dev/null 2>&1; then
        udevadm control --reload-rules >/dev/null 2>&1 || true
        udevadm trigger --subsystem-match=hidraw --subsystem-match=misc >/dev/null 2>&1 || true
    fi
    if [ -d /run/systemd/system ] && command -v systemctl >/dev/null 2>&1; then
        systemctl daemon-reload >/dev/null 2>&1 || true
        systemctl enable --now dualflux-priv.socket >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor >/dev/null 2>&1 || true
    fi
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database -q /usr/share/applications >/dev/null 2>&1 || true
    fi
fi
exit 0
EOF
chmod 0755 "$pkg/DEBIAN/postinst"

cat > "$pkg/DEBIAN/prerm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
    if [ -d /run/systemd/system ] && command -v systemctl >/dev/null 2>&1; then
        systemctl disable --now dualflux-priv.socket >/dev/null 2>&1 || true
    fi
fi
exit 0
EOF
chmod 0755 "$pkg/DEBIAN/prerm"

cat > "$pkg/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
    if [ -d /run/systemd/system ] && command -v systemctl >/dev/null 2>&1; then
        systemctl daemon-reload >/dev/null 2>&1 || true
    fi
    if command -v udevadm >/dev/null 2>&1; then
        udevadm control --reload-rules >/dev/null 2>&1 || true
    fi
fi
exit 0
EOF
chmod 0755 "$pkg/DEBIAN/postrm"

main_deb="$out_dir/dualflux-ubuntu-debian-amd64.deb"
dpkg-deb --root-owner-group --build "$pkg" "$main_deb" >/dev/null

# ============================================================
# 2. Optional 1000 Hz USB Overclock DKMS Package (dualflux-usb-oc-dkms-all.deb)
# ============================================================
dkms_pkg="$work/dualflux-usb-oc-dkms"
mkdir -p -- "$dkms_pkg/DEBIAN"

src_dest="$dkms_pkg/usr/src/dualflux-usb-oc-${version}"
install -Dm644 -- "$repo_root/packaging/kmod/dualflux_usb_oc.c" "$src_dest/dualflux_usb_oc.c"
install -Dm644 -- "$repo_root/packaging/kmod/Makefile" "$src_dest/Makefile"
sed "s/@PKGVER@/${version}/g" "$repo_root/packaging/arch/dualflux-usb-oc-dkms/dkms.conf" \
    | install -Dm644 /dev/stdin "$src_dest/dkms.conf"
install -Dm644 -- "$repo_root/packaging/arch/dualflux-usb-oc-dkms/dualflux-usb-oc.conf" \
    "$dkms_pkg/usr/lib/modules-load.d/dualflux-usb-oc.conf"
install -Dm644 -- "$repo_root/packaging/arch/dualflux-usb-oc-dkms/dualflux-usb-oc-modprobe.conf" \
    "$dkms_pkg/usr/lib/modprobe.d/dualflux-usb-oc.conf"
install -Dm644 -- "$repo_root/LICENSE" \
    "$dkms_pkg/usr/share/doc/dualflux-usb-oc-dkms/copyright"

dkms_kb=$(du -sk "$dkms_pkg" | awk '{print $1}')

cat > "$dkms_pkg/DEBIAN/control" <<EOF
Package: dualflux-usb-oc-dkms
Version: ${version}
Section: kernel
Priority: optional
Architecture: all
Installed-Size: ${dkms_kb}
Maintainer: xy1092 <https://github.com/xy1092/dualflux>
Homepage: https://github.com/xy1092/dualflux
Depends: dkms, build-essential
Recommends: linux-headers-generic | linux-headers-amd64
Description: DKMS kernel module for 1000 Hz USB HID polling on Sony DualSense
 Overrides the DualSense (054c:0ce6) USB descriptor bInterval on xHCI hosts
 to unlock native 1000 Hz wired polling via DKMS.
EOF

cat > "$dkms_pkg/DEBIAN/postinst" <<EOF
#!/bin/sh
set -e
if [ "\$1" = "configure" ] && command -v dkms >/dev/null 2>&1; then
    dkms add -m dualflux-usb-oc -v ${version} >/dev/null 2>&1 || true
    dkms build -m dualflux-usb-oc -v ${version} || true
    dkms install -m dualflux-usb-oc -v ${version} || true
    modprobe dualflux_usb_oc >/dev/null 2>&1 || true
fi
exit 0
EOF
chmod 0755 "$dkms_pkg/DEBIAN/postinst"

cat > "$dkms_pkg/DEBIAN/prerm" <<EOF
#!/bin/sh
set -e
if [ "\$1" = "remove" ] || [ "\$1" = "purge" ] || [ "\$1" = "upgrade" ]; then
    if command -v dkms >/dev/null 2>&1; then
        dkms remove -m dualflux-usb-oc -v ${version} --all >/dev/null 2>&1 || true
    fi
fi
exit 0
EOF
chmod 0755 "$dkms_pkg/DEBIAN/prerm"

dkms_deb="$out_dir/dualflux-usb-oc-dkms-all.deb"
dpkg-deb --root-owner-group --build "$dkms_pkg" "$dkms_deb" >/dev/null

(
    cd -- "$out_dir"
    sha256sum dualflux-ubuntu-debian-amd64.deb > dualflux-ubuntu-debian-amd64.deb.sha256
    sha256sum dualflux-usb-oc-dkms-all.deb > dualflux-usb-oc-dkms-all.deb.sha256
    ls -lh dualflux-ubuntu-debian-amd64.deb* dualflux-usb-oc-dkms-all.deb*
)
