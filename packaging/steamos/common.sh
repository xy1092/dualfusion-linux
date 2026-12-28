#!/usr/bin/env bash
# Shared by the installer, uninstaller and bundle builder. No action on source.
set -euo pipefail

die() { printf 'DualFusion: %s\n' "$*" >&2; exit 1; }

preview() {
    printf '  '
    printf '%q ' "$@"
    printf '\n'
}

run() {
    if (( dry_run )); then preview "$@"; else "$@"; fi
}

# A bundle has bin/ and decky/ next to these scripts. A checkout has neither.
init_paths() {
    base=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
    if [[ -d $base/bin ]]; then
        bin_dir=$base/bin
        decky_dir=$base/decky
        kmod_src=$base/kmod
    else
        bin_dir=$base/../../target/release
        decky_dir=$base/../../ui/steamos-decky
        if [[ -d $base/kmod ]]; then kmod_src=$base/kmod; else kmod_src=$base/../kmod; fi
    fi
    binaries=(dualfusiond dualfusionctl dualfusion-overlay)
    helper=dualfusion-priv-helper
    socket=dualfusion-priv.socket
    oc_service=dualfusion-oc-kmod.service
    system_units=(dualfusion-priv@.service "$socket" "$oc_service")
    helper_dir=/var/lib/dualfusion/bin
    # shellcheck disable=SC2034
    kmod_dir=/var/lib/dualfusion/kmod
    system_dir=/etc/systemd/system
    units=(dualfusiond.service dualfusion-overlay.service)
    wireplumber_rule=51-dualfusion-dualsense-audio.conf
    plugin_files=(plugin.json package.json main.py dist/index.js)
    kmod_files=(dualfusion_usb_oc.c Makefile)
    rule=70-dualfusion.rules
    rule_path=/etc/udev/rules.d/$rule
    script_files=(common.sh install-oc-kmod.sh uninstall-steamos.sh "$rule")
}

need_value() {
    [[ -n ${2:-} && $2 != --* ]] || die "Expected a value after $1"
}

require_payload() {
    local name
    for name in "${binaries[@]}" "$helper"; do
        [[ -f $bin_dir/$name && -x $bin_dir/$name && -s $bin_dir/$name ]] ||
            die "Missing executable: $bin_dir/$name (use --bin-dir)"
    done
    for name in "${system_units[@]}"; do
        [[ -s $base/systemd-system/$name ]] || die "Missing system unit: $name"
    done
    for name in "${units[@]}"; do
        [[ -s $base/systemd/$name ]] || die "Missing unit: $name"
    done
    [[ -s $base/wireplumber/$wireplumber_rule ]] || die "Missing WirePlumber rule: $wireplumber_rule"
    for name in "${script_files[@]}"; do
        [[ -f $base/$name && -s $base/$name ]] || die "Missing $name"
    done
    for name in "${kmod_files[@]}"; do
        [[ -f $kmod_src/$name && -s $kmod_src/$name ]] || die "Missing kmod source: $kmod_src/$name"
    done
    if (( decky )); then
        for name in "${plugin_files[@]}"; do
            [[ -f $decky_dir/$name && -s $decky_dir/$name ]] ||
                die "Missing Decky runtime: $decky_dir/$name (build the frontend first)"
        done
    fi
}

parse_home_options() {
    init_paths
    dry_run=0
    sandbox=0
    no_sudo=0
    no_systemd=0
    decky=auto
    prefix=${HOME:?HOME must be set}
    while (($#)); do
        case $1 in
            --prefix) need_value "$@"; prefix=$2; sandbox=1; shift ;;
            --no-sudo) no_sudo=1 ;;
            --no-systemd) no_systemd=1 ;;
            --dry-run) dry_run=1 ;;
            --with-decky) decky=1 ;;
            --without-decky) decky=0 ;;
            --bin-dir) need_value "$@"; bin_dir=$2; shift ;;
            --decky-dir) need_value "$@"; decky_dir=$2; shift ;;
            -h|--help)
                printf '%s\n' "Usage: $0 [--prefix HOME] [--dry-run] [--no-sudo] [--no-systemd]" \
                    '  --prefix HOME    stage files only, never contact systemd or udev' \
                    '  --without-decky  leave Decky untouched' \
                    '  install only:    --with-decky --bin-dir DIR --decky-dir DIR'
                exit 0 ;;
            *) die "Unknown option: $1 (see --help)" ;;
        esac
        shift
    done
    prefix=$(realpath -m -- "$prefix")
    case $prefix in
        /|/usr|/usr/*|/etc|/etc/*) die "Refusing system directory as a home: $prefix" ;;
    esac
    # Do not operate on the login session when HOME is redirected (e.g. tests).
    if (( ! sandbox )); then
        local login_home
        login_home=$(getent passwd "$(id -u)" | cut -d: -f6) || die 'Cannot determine login home; use --prefix'
        if [[ $prefix != "$(realpath -m -- "$login_home")" ]]; then sandbox=1; fi
    fi
    if (( sandbox )); then
        no_sudo=1
        no_systemd=1
    elif (( EUID == 0 )); then
        die 'Run as the desktop user, not root'
    fi

    plugin=$prefix/homebrew/plugins/DualFusion
    wireplumber_dir=$prefix/.config/wireplumber/wireplumber.conf.d
    receipts=$prefix/.local/share/dualfusion-steamos
    scripts=$receipts/scripts
    [[ ! -L $scripts ]] || die 'Invalid scripts directory'
    if [[ $decky == auto ]]; then
        decky=0
        if [[ -d $prefix/homebrew/plugins || -e $receipts/plugin.json ]]; then decky=1; fi
    fi
    [[ ! -L $receipts && ! -L $receipts/$rule ]] || die 'Invalid receipt directory or rule receipt'
    if (( sandbox )); then
        local dir
        for dir in "$prefix/.local/bin" "$prefix/.config/systemd/user" "$wireplumber_dir" "$receipts" "$scripts" "$plugin/dist"; do
            [[ $(realpath -m -- "$dir") == "$prefix/"* ]] || die "Path escapes prefix: $dir"
        done
    fi
}

# Receipts record hashes only. Never source a state file or take paths from it.
digest() { sha256sum < "$1" | cut -d' ' -f1; }

receipt() {
    local name=${1##*/}
    # The saved rule and the system-wide rule are separate installations.
    if [[ $1 == "$scripts/"* ]]; then name=script.$name; fi
    printf '%s/%s\n' "$receipts" "$name"
}

owned() {
    local path=$1 stamp
    stamp=$(receipt "$path")
    [[ -f $path && ! -L $path && ! -L $stamp ]] || return 1
    if [[ -f $stamp ]]; then
        [[ $(<"$stamp") == "$(digest "$path")" ]]
        return
    fi
    # The previous bootstrap left these exact copies without receipts.
    # Migrate only known, unmodified bytes, never arbitrary user scripts.
    case "$path:$(digest "$path")" in
        "$scripts/common.sh:ccb96251bbf387d34e446ec635ebf00f4f718e8902b6eb25ec47fa3ff6e3b16f" | \
        "$scripts/uninstall-steamos.sh:83f273b1ecb9a37b8385c3b6a0568c540d95c7ca481cc77d9885885a4545f9a4" | \
        "$scripts/$rule:10a0d7249ba0ec4c366643d0e8044c3164e9d6934902069ff0ecc745451b48a1") return 0 ;;
        *) return 1 ;;
    esac
}

# --no-sudo and redirected homes only display system operations.
udev_step() {
    if (( no_sudo || dry_run )); then preview sudo "$@"; else sudo "$@"; fi
}

system_targets() {
    local name
    system_paths=("$helper_dir/$helper" "$rule_path")
    for name in "${system_units[@]}"; do system_paths+=("$system_dir/$name"); done
}

manual_removal() {
    local name=${1##*/} hash
    if [[ -f $receipts/$name ]]; then hash=$(<"$receipts/$name")
    elif [[ -f $scripts/$name ]]; then hash=$(digest "$scripts/$name")
    else return 0
    fi
    printf '  echo "%s  %s" | sha256sum -c - && sudo rm -f -- %q\n' "$hash" "$1" "$1"
}

reload_rules() {
    udev_step udevadm control --reload-rules || return 1
    udev_step udevadm trigger --action=change --subsystem-match=misc --sysname-match=uhid --sysname-match=uinput
}

user_systemctl() {
    if (( no_systemd || dry_run )); then preview systemctl --user "$@"; else systemctl --user "$@"; fi
}
