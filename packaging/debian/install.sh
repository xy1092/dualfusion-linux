#!/usr/bin/env bash
set -euo pipefail

repo="xy1092/dualfusion-linux"
version="latest"
mirror=""
local_deb=""
with_dkms=0
no_enable=0
allow_unverified=0
dry_run=0
do_uninstall=0

usage() {
    cat <<'EOF'
DualFusion Linux — Debian / Ubuntu One-Line Installer

Usage:
  curl -fsSL https://raw.githubusercontent.com/xy1092/dualfusion-linux/main/packaging/debian/install.sh | bash
  curl -fsSL ... | bash -s -- [OPTIONS]

Options:
  --version TAG       Release tag to install (default: latest, e.g. v0.2.0)
  --repo OWNER/REPO   GitHub repository (default: xy1092/dualfusion-linux)
  --mirror PREFIX     Optional URL prefix for GitHub downloads (e.g. https://gh-proxy.example/)
  --deb FILE          Install from a local dualfusion-ubuntu-debian-amd64.deb instead of downloading
  --with-dkms         Also install dualfusion-usb-oc-dkms (1000 Hz wired USB polling module)
  --no-enable         Install packages without enabling/starting user systemd services
  --allow-unverified  Permit a missing external .sha256 only (never a mismatch)
  --uninstall         Remove DualFusion packages and disable user services
  --dry-run           Print planned steps without modifying the system
  -h, --help          Show this help
EOF
}

die() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

need_value() {
    (($# >= 2 && ${#2} > 0)) || die "Missing value for $1"
}

run_cmd() {
    if (( dry_run )); then
        printf '[dry-run]'
        printf ' %q' "$@"
        printf '\n'
    else
        "$@"
    fi
}

while (($#)); do
    case "$1" in
        --version) need_value "$@"; version=$2; shift ;;
        --repo) need_value "$@"; repo=$2; shift ;;
        --mirror) need_value "$@"; mirror=$2; shift ;;
        --deb) need_value "$@"; local_deb=$2; shift ;;
        --with-dkms) with_dkms=1 ;;
        --no-enable) no_enable=1 ;;
        --allow-unverified) allow_unverified=1 ;;
        --uninstall) do_uninstall=1 ;;
        --dry-run) dry_run=1 ;;
        -h|--help) usage; exit 0 ;;
        *) die "Unknown option: $1 (use --help for usage)" ;;
    esac
    shift
done

[[ $(uname -s) == Linux && $(uname -m) == x86_64 ]] || die "DualFusion .deb package requires x86_64 Linux"
command -v apt-get >/dev/null || die "apt-get not found; this installer is for Debian / Ubuntu derivatives"

as_root=()
if [[ ${EUID:-$(id -u)} -ne 0 ]]; then
    command -v sudo >/dev/null || die "sudo is required to install .deb packages"
    as_root=(sudo)
fi

if (( do_uninstall )); then
    printf '==> Disabling user services...\n'
    if [[ ${EUID:-$(id -u)} -ne 0 ]] && command -v systemctl >/dev/null; then
        run_cmd systemctl --user disable --now dualfusion-desktop.service dualfusion-overlay.service dualfusiond.service || true
    fi
    printf '==> Removing DualFusion packages via apt...\n'
    run_cmd "${as_root[@]}" apt-get remove -y dualfusion dualfusion-usb-oc-dkms || true
    printf '==> DualFusion uninstalled.\n'
    exit 0
fi

command -v sha256sum >/dev/null || die "Missing required command: sha256sum"

if [[ $version == latest ]]; then
    base_url="https://github.com/$repo/releases/latest/download"
else
    base_url="https://github.com/$repo/releases/download/$version"
fi

verify_sha() {
    local file=$1
    local sha_file=$2
    if [[ -f $sha_file ]]; then
        printf '==> Verifying SHA256 for %s...\n' "$(basename -- "$file")"
        mapfile -t lines < "$sha_file"
        (( ${#lines[@]} == 1 )) || die "Expected one SHA256 line in $sha_file"
        local checksum=${lines[0]}
        [[ $checksum =~ ^([[:xdigit:]]{64})([[:space:]].*)?$ ]] || die "Invalid SHA256 format in $sha_file"
        printf '%s  %s\n' "${BASH_REMATCH[1]}" "$file" | sha256sum --check -
    elif (( allow_unverified )); then
        printf 'WARNING: missing external .sha256 for %s (--allow-unverified set)\n' "$(basename -- "$file")" >&2
    else
        die "Missing external .sha256 for $(basename -- "$file"); refusing to install without --allow-unverified"
    fi
}

download_asset() {
    local asset=$1
    local dest=$2
    local sha_dest="${dest}.sha256"
    command -v curl >/dev/null || die "Missing required command: curl"
    local url="${mirror}${base_url}/${asset}"
    local sha_url="${mirror}${base_url}/${asset}.sha256"

    if (( dry_run )); then
        printf '[dry-run] download %s -> %s\n' "$url" "$dest"
        return 0
    fi

    printf '==> Downloading %s (%s)...\n' "$asset" "$version"
    curl -fL --retry 3 --retry-delay 2 --progress-bar -o "$dest" -- "$url" \
        || die "Download failed: $url"
    if ! curl -fsSL --retry 2 -o "$sha_dest" -- "$sha_url"; then
        rm -f -- "$sha_dest"
    fi
    verify_sha "$dest" "$sha_dest"
}

work=$(mktemp -d "${TMPDIR:-/tmp}/dualfusion-deb-install.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT

debs_to_install=()
main_deb="$work/dualfusion-ubuntu-debian-amd64.deb"

if [[ -n $local_deb ]]; then
    [[ -f $local_deb ]] || die "Local .deb file not found: $local_deb"
    cp -- "$local_deb" "$main_deb"
    if [[ -f "$local_deb.sha256" ]]; then
        cp -- "$local_deb.sha256" "${main_deb}.sha256"
        verify_sha "$main_deb" "${main_deb}.sha256"
    elif (( ! allow_unverified )); then
        printf '==> Installing local .deb without sidecar .sha256: %s\n' "$local_deb"
    fi
else
    download_asset "dualfusion-ubuntu-debian-amd64.deb" "$main_deb"
fi
debs_to_install+=("$main_deb")

if (( with_dkms )); then
    dkms_deb="$work/dualfusion-usb-oc-dkms-all.deb"
    download_asset "dualfusion-usb-oc-dkms-all.deb" "$dkms_deb"
    debs_to_install+=("$dkms_deb")
fi

printf '==> Installing DualFusion via apt-get (resolving runtime dependencies)...\n'
run_cmd "${as_root[@]}" apt-get update
run_cmd "${as_root[@]}" apt-get install -y "${debs_to_install[@]}"

if (( ! no_enable )); then
    if [[ ${EUID:-$(id -u)} -eq 0 ]]; then
        printf '\nNote: running as root — enable user services as your desktop user:\n'
        printf '  systemctl --user daemon-reload\n'
        printf '  systemctl --user enable --now dualfusiond.service dualfusion-desktop.service\n'
    elif command -v systemctl >/dev/null; then
        printf '==> Enabling DualFusion user services & refreshing WirePlumber...\n'
        run_cmd systemctl --user daemon-reload
        run_cmd systemctl --user enable --now dualfusiond.service dualfusion-desktop.service
        run_cmd systemctl --user try-restart wireplumber.service || true
    fi
fi

printf '\n==> DualFusion installed successfully!\n'
printf '    • System tray & GTK 4 flyout: active (or launch from app menu: DualFusion)\n'
printf '    • Hold DualSense Mute button to open the 760px transparent Radial HUD\n'
printf '    • To uninstall later: sudo apt remove dualfusion\n'
