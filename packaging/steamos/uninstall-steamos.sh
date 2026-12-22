#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
set -euo pipefail
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
parse_home_options "$@"

printf 'Uninstalling DualFusion from %s\n' "$prefix"
remove_file() {
    local path=$1 stamp
    stamp=$(receipt "$path")
    if [[ -e $path || -L $path ]]; then
        if ! owned "$path"; then
            printf 'Preserving unmanaged or changed file: %s\n' "$path"
            return
        fi
        run rm -f -- "$path"
    fi
    run rm -f -- "$stamp"
}

# Stop only services we installed, before removing their executables.
if (( no_systemd )); then echo 'Skipping session changes. User service commands:'; fi
managed=()
for name in "${units[@]}"; do
    if owned "$prefix/.config/systemd/user/$name"; then managed+=("$name"); fi
done
if (( ${#managed[@]} )); then user_systemctl disable --now "${managed[@]}"; fi
for name in "${units[@]}"; do remove_file "$prefix/.config/systemd/user/$name"; done
if (( ${#managed[@]} )); then user_systemctl daemon-reload; fi
for name in "${binaries[@]}"; do
    binary=$prefix/.local/bin/$name
    unit=$prefix/.config/systemd/user/$name.service
    if owned "$binary" && [[ -e $unit || -L $unit ]] && ! owned "$unit"; then
        printf 'WARNING: retaining modified unit %s but removing %s; disable or update the unit manually.\n' \
            "$unit" "$binary" >&2
    fi
    remove_file "$binary"
done
if (( decky )); then
    had_plugin=0
    if [[ -f $receipts/plugin.json ]]; then had_plugin=1; fi
    for name in "${plugin_files[@]}"; do remove_file "$plugin/$name"; done
    if (( had_plugin )); then run rmdir -- "$plugin/dist" "$plugin" 2>/dev/null || :; fi
fi

if (( no_sudo )); then
    echo 'Skipping udev. Only if you manually installed this exact rule:'
    manual_rule_removal
    reload_rules
elif owned "$rule_path"; then
    udev_step rm -f -- "$rule_path"
    reload_rules
    run rm -f -- "$receipts/$rule"
elif [[ -e $rule_path || -L $rule_path ]]; then
    printf 'Preserving unmanaged or changed file: %s\n' "$rule_path"
else
    run rm -f -- "$receipts/$rule"
fi
for name in "${script_files[@]}"; do remove_file "$scripts/$name"; done
run rmdir -- "$scripts" "$receipts" 2>/dev/null || :
echo 'Profiles and other user data are preserved. Reconnect the controller and reload Decky.'
