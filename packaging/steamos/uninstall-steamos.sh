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
had_wp=0
if owned "$wireplumber_dir/$wireplumber_rule"; then had_wp=1; fi
remove_file "$wireplumber_dir/$wireplumber_rule"
if (( had_wp )); then
    run rmdir -- "$wireplumber_dir" "$prefix/.config/wireplumber" 2>/dev/null || :
    user_systemctl try-restart wireplumber.service || :
fi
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

system_targets
if (( no_sudo )); then
    echo 'Skipping system changes. Only if you manually installed these files:'
    udev_step systemctl disable --now "$socket"
    udev_step systemctl disable --now "$oc_service"
    for path in "${system_paths[@]}"; do manual_removal "$path"; done
    udev_step rm -rf -- "$kmod_dir"
    udev_step rmdir -- "$helper_dir" "${helper_dir%/*}"
    udev_step systemctl daemon-reload
    reload_rules
else
    if owned "$system_dir/$socket"; then udev_step systemctl disable --now "$socket"; fi
    if owned "$system_dir/$oc_service"; then udev_step systemctl disable --now "$oc_service" || :; fi
    if [[ -d $kmod_dir ]]; then udev_step rm -rf -- "$kmod_dir"; fi
    for path in "${system_paths[@]}"; do
        if owned "$path"; then
            udev_step rm -f -- "$path"
            if [[ $path == "$rule_path" ]]; then reload_rules; fi
            if [[ $path == "$helper_dir/$helper" ]]; then
                udev_step rmdir -- "$helper_dir" "${helper_dir%/*}" 2>/dev/null || :
            fi
        elif [[ -e $path || -L $path ]]; then
            printf 'Preserving unmanaged or changed file: %s\n' "$path"
            continue
        fi
        run rm -f -- "$(receipt "$path")"
    done
    udev_step systemctl daemon-reload
fi
for name in "$helper" "${system_units[@]}"; do remove_file "$scripts/$name"; done
for name in "${kmod_files[@]}"; do remove_file "$scripts/kmod/$name"; done
for name in "${script_files[@]}"; do remove_file "$scripts/$name"; done
run rmdir -- "$scripts/kmod" "$scripts" "$receipts" 2>/dev/null || :
echo 'Profiles and other user data are preserved. Reconnect the controller and reload Decky.'
