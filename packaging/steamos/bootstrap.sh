#!/usr/bin/env bash
set -euo pipefail

repo="xy1092/dualfusion-linux"
version="latest"
mirror=""
archive=""
allow_unverified=0
forward_args=()

usage() {
    cat <<'EOF'
DualFusion Linux — SteamOS One-Line Installer

Usage:
  curl -fsSL https://raw.githubusercontent.com/xy1092/dualfusion-linux/main/packaging/steamos/bootstrap.sh | bash
  curl -fsSL ... | bash -s -- [OPTIONS]

Bootstrap options:
  --version TAG     Release tag to install (default: latest, e.g. v0.1.0)
  --repo OWNER/REPO GitHub repository (default: xy1092/dualfusion-linux)
  --mirror PREFIX   Optional URL prefix for GitHub downloads (e.g. https://gh-proxy.example/)
  --archive FILE    Use a local dualfusion-steamos-x86_64.tar.gz instead of downloading
  --allow-unverified  Permit a missing external .sha256 only (never a mismatch)
  -h, --help        Show this help

Forwarded install-steamos.sh options:
  --dry-run, --no-sudo, --no-systemd, --with-decky, --without-decky, --prefix DIR
EOF
}

die() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

need_value() {
    (($# >= 2 && ${#2} > 0)) || die "Missing value for $1"
}

prefix_override=""
dry_run=0
while (($#)); do
    case "$1" in
        --version) need_value "$@"; version=$2; shift ;;
        --repo) need_value "$@"; repo=$2; shift ;;
        --mirror) need_value "$@"; mirror=$2; shift ;;
        --archive) need_value "$@"; archive=$2; shift ;;
        --allow-unverified) allow_unverified=1 ;;
        --prefix)
            need_value "$@"
            prefix_override=$2
            forward_args+=("$1" "$2")
            shift
            ;;
        --dry-run)
            dry_run=1
            forward_args+=("$1")
            ;;
        --no-sudo|--no-systemd|--with-decky|--without-decky)
            forward_args+=("$1")
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            die "Unknown option: $1 (use --help for usage)"
            ;;
    esac
    shift
done

[[ $(uname -s) == Linux && $(uname -m) == x86_64 ]] || die "DualFusion SteamOS bundle requires x86_64 Linux"
if [[ ${EUID:-$(id -u)} -eq 0 && -z $prefix_override ]]; then
    die "Run as your normal desktop user (e.g. deck), not with sudo."
fi
for cmd in tar sha256sum; do
    command -v "$cmd" >/dev/null || die "Missing required command: $cmd"
done

work=$(mktemp -d "${TMPDIR:-/tmp}/dualfusion-bootstrap.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT

tarball="$work/dualfusion-steamos-x86_64.tar.gz"
sha_file="$work/dualfusion-steamos-x86_64.tar.gz.sha256"

if [[ -n $archive ]]; then
    [[ -f $archive ]] || die "Local archive not found: $archive"
    cp -- "$archive" "$tarball"
    if [[ -e "$archive.sha256" || -L "$archive.sha256" ]]; then
        [[ -f "$archive.sha256" ]] || die 'Invalid local checksum file'
        cp -- "$archive.sha256" "$sha_file"
    fi
else
    command -v curl >/dev/null || die "Missing required command: curl"
    if [[ $version == latest ]]; then
        base_url="https://github.com/$repo/releases/latest/download"
    else
        base_url="https://github.com/$repo/releases/download/$version"
    fi
    url="${mirror}${base_url}/dualfusion-steamos-x86_64.tar.gz"
    sha_url="${mirror}${base_url}/dualfusion-steamos-x86_64.tar.gz.sha256"

    printf '==> Downloading DualFusion (%s) from %s\n' "$version" "$url"
    curl -fL --retry 3 --retry-delay 2 --progress-bar -o "$tarball" -- "$url" \
        || die "Download failed. Check that a GitHub Release exists for $repo ($version)."

    if ! curl -fsSL --retry 2 -o "$sha_file" -- "$sha_url"; then
        rm -f -- "$sha_file"
    fi
fi

if [[ -f $sha_file ]]; then
    printf '==> Verifying release archive SHA256...\n'
    # Only use the digest, never open a filename from a remote checksum.
    mapfile -t lines < "$sha_file"
    (( ${#lines[@]} == 1 )) || die 'Expected one external SHA256'
    checksum=${lines[0]}
    [[ $checksum =~ ^([[:xdigit:]]{64})([[:space:]].*)?$ ]] || die 'Invalid external SHA256'
    expected=${BASH_REMATCH[1]}
    printf '%s  %s\n' "$expected" "$tarball" | sha256sum --check -
elif (( allow_unverified )); then
    printf 'WARNING: missing external .sha256; --allow-unverified explicitly requested\n' >&2
else
    die 'Missing external .sha256; refusing to install without --allow-unverified'
fi

printf '==> Extracting archive...\n'
tar -xzf "$tarball" -C "$work"
bundle="$work/dualfusion-steamos-x86_64"
[[ -d $bundle ]] || die "Unexpected archive layout: missing dualfusion-steamos-x86_64/"

printf '==> Verifying bundle integrity (SHA256SUMS)...\n'
(cd -- "$bundle" && sha256sum --check SHA256SUMS)

printf '==> Running SteamOS installer...\n'
"$bundle/install-steamos.sh" "${forward_args[@]}"

if (( ! dry_run )); then
    target_home=${prefix_override:-$HOME}
    uninstaller="$target_home/.local/share/dualfusion-steamos/scripts/uninstall-steamos.sh"
    if [[ -f $uninstaller && -x $uninstaller ]]; then
        printf '\n==> DualFusion installed! To uninstall later, run:\n    %q\n' "$uninstaller"
    else
        echo '==> DualFusion installed. To uninstall, extract the same release and run its uninstall-steamos.sh.'
    fi
fi
