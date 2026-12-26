#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
set -euo pipefail
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
init_paths

name=dualfusion-steamos-x86_64
output=
guide=$base/STEAMOS-INSTALL.md
decky=1
test_bundle=0
while (($#)); do
    case $1 in
        --bin-dir) need_value "$@"; bin_dir=$2; shift ;;
        --decky-dir) need_value "$@"; decky_dir=$2; shift ;;
        --output) need_value "$@"; output=$2; shift ;;
        --test-bundle) test_bundle=1 ;;
        -h|--help)
            printf '%s\n' "Usage: $0 [--bin-dir DIR] [--decky-dir DIR] [--output FILE] [--test-bundle]" \
                '  Requires prebuilt SteamOS x86_64 binaries and the Decky dist/index.js.' \
                '  --test-bundle accepts fixtures; marked bundles are for isolated --prefix tests only.'
            exit 0 ;;
        *) die "Unknown option: $1" ;;
    esac
    shift
done
if [[ -z $output ]]; then
    if (( test_bundle )); then output=$base/dist/$name-test.tar.gz
    else output=$base/dist/$name.tar.gz
    fi
fi
require_payload
[[ -s $guide ]] || die "Missing guide: $guide"
[[ ! -d $output ]] || die '--output must name a file'

# Never silently ship a Nix loader or a host-specific RUNPATH to a Steam Deck.
if (( ! test_bundle )); then
    command -v readelf >/dev/null || die 'Install binutils (readelf) to validate the target'
    for file in "${binaries[@]}" "$helper"; do
        elf=$(LC_ALL=C readelf -h -l -d -- "$bin_dir/$file") || die "Not ELF: $file"
        [[ $elf == *'Advanced Micro Devices X86-64'* && $elf == *'ELF64'* ]] ||
            die "Not x86_64: $file"
        [[ $elf =~ Type:[[:space:]]+(EXEC|DYN) && $elf =~ Entry[[:space:]]point[[:space:]]address:[[:space:]]+0x[1-9a-fA-F] ]] ||
            die "Not an executable ELF: $file"
        [[ $elf != *'/nix/store/'* ]] || die "$file references the Nix store; build in a SteamOS-compatible SDK"
    done
fi

mkdir -p -- "$(dirname -- "$output")"
work=$(mktemp -d -- "$(dirname -- "$output")/.dualfusion-build.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
bundle=$work/$name
mkdir -p -- "$bundle"
for file in "${binaries[@]}" "$helper"; do install -Dm755 -- "$bin_dir/$file" "$bundle/bin/$file"; done
for file in "${plugin_files[@]}"; do install -Dm644 -- "$decky_dir/$file" "$bundle/decky/$file"; done
for file in "${units[@]}"; do install -Dm644 -- "$base/systemd/$file" "$bundle/systemd/$file"; done
install -Dm644 -- "$base/wireplumber/$wireplumber_rule" "$bundle/wireplumber/$wireplumber_rule"
for file in "${kmod_files[@]}"; do install -Dm644 -- "$kmod_src/$file" "$bundle/kmod/$file"; done
for file in "${system_units[@]}"; do install -Dm644 -- "$base/systemd-system/$file" "$bundle/systemd-system/$file"; done
install -m644 -- "$base/$rule" "$guide" "$bundle/"
install -m755 -- "$base/common.sh" "$base/install-steamos.sh" "$base/install-oc-kmod.sh" "$base/uninstall-steamos.sh" "$bundle/"
if (( test_bundle )); then
    echo 'WARNING: test-only bundle, not a SteamOS release.' >&2
    printf '%s\n' 'Not for distribution' > "$bundle/TEST-ONLY"
fi
(
    cd -- "$bundle"
    sha256sum -- bin/* decky/*.{py,json} decky/dist/index.js kmod/* systemd/*.service systemd-system/* wireplumber/*.conf ./*.sh ./*.rules ./*.md > SHA256SUMS
)
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@${SOURCE_DATE_EPOCH:-0}" \
    -C "$work" -czf "$work/archive.tar.gz" "$name"
mv -fT -- "$work/archive.tar.gz" "$output"
sha256sum -- "$output"
