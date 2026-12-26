#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
set -euo pipefail
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
parse_home_options "$@"

if [[ -e $base/TEST-ONLY && $sandbox == 0 ]]; then
    die 'Test bundle: use --prefix with an isolated home'
fi
if (( ! dry_run )); then require_payload; fi

sources=()
targets=()
modes=()
privileged=()
add_file() {
    local target=$2
    if [[ -e $target || -L $target ]]; then
        owned "$target" || die "Refusing to replace an unmanaged or edited file: $target"
    fi
    local stamp
    stamp=$(receipt "$target")
    [[ ! -L $stamp && ( ! -e $stamp || -f $stamp ) ]] || die "Invalid receipt for $target"
    sources+=("$1")
    targets+=("$target")
    modes+=("$3")
    privileged+=("${4:-0}")
}

for name in "${binaries[@]}"; do
    add_file "$bin_dir/$name" "$prefix/.local/bin/$name" 0755
done
for name in "${units[@]}"; do
    add_file "$base/systemd/$name" "$prefix/.config/systemd/user/$name" 0644
done
add_file "$base/wireplumber/$wireplumber_rule" "$wireplumber_dir/$wireplumber_rule" 0644
for name in "${script_files[@]}"; do
    mode=0755
    if [[ $name == "$rule" ]]; then mode=0644; fi
    add_file "$base/$name" "$scripts/$name" "$mode"
done
for name in "${kmod_files[@]}"; do
    add_file "$kmod_src/$name" "$scripts/kmod/$name" 0644
done
if (( decky )); then
    for name in "${plugin_files[@]}"; do
        add_file "$decky_dir/$name" "$plugin/$name" 0644
    done
fi

printf 'Installing DualFusion under %s\n' "$prefix"
if (( no_sudo )); then echo 'Skipping system-wide changes. Manual commands:'; fi

# Keep manual-install payloads available after bootstrap removes its archive.
add_system() {
    local src=$1 dest=$2 mode=$3
    if [[ $dest != "$rule_path" ]]; then add_file "$src" "$scripts/${dest##*/}" "$mode"; fi
    if (( no_sudo || dry_run )); then
        udev_step install -D -o root -g root -m "$mode" -- "$scripts/${dest##*/}" "$dest"
    else
        add_file "$src" "$dest" "$mode" 1
    fi
}
add_system "$base/$rule" "$rule_path" 0644
add_system "$bin_dir/$helper" "$helper_dir/$helper" 0755
for name in "${system_units[@]}"; do add_system "$base/systemd-system/$name" "$system_dir/$name" 0644; done

# Stage beside each destination. Only fixed system targets need elevation;
# all receipts and backups of home files remain owned by the desktop user.
stages=()
destinations=()
elevated=()
committing=0
new_socket=0
if (( ! no_sudo && ! dry_run )) && [[ ! -e $system_dir/$socket ]]; then new_socket=1; fi
stage_file() {
    local dest=$1 root=${2:-0} dir tmp
    dir=${dest%/*}
    admin=()
    if (( root )); then admin=(sudo); fi
    "${admin[@]}" mkdir -p -- "$dir"
    tmp=$("${admin[@]}" mktemp -d -- "$dir/.dualfusion.XXXXXXXX")
    stages+=("$tmp")
    destinations+=("$dest")
    elevated+=("$root")
    if (( root )); then sudo chmod 0755 -- "$tmp"; fi
    if [[ -f $dest ]]; then "${admin[@]}" ln -T -- "$dest" "$tmp/old"; fi
    staged=$tmp/new
}

cleanup() {
    local i dir dest
    if (( committing && new_socket )) && [[ -f $system_dir/$socket ]]; then
        sudo systemctl disable --now "$socket" || :
    fi
    for i in "${!stages[@]}"; do
        admin=()
        if (( elevated[i] )); then admin=(sudo); fi
        dir=${stages[i]}
        dest=${destinations[i]}
        if (( committing )) && [[ ! -e $dir/new ]]; then
            if [[ -f $dir/old ]]; then
                "${admin[@]}" mv -fT -- "$dir/old" "$dest" || {
                    printf 'Rollback failed; recover %s from %s/old\n' "$dest" "$dir" >&2
                    continue
                }
            else
                "${admin[@]}" rm -f -- "$dest"
            fi
        fi
        "${admin[@]}" rm -rf -- "$dir"
    done
    if (( committing && ! no_sudo && ! dry_run )); then sudo systemctl daemon-reload || :; fi
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

upgrade=0
if [[ -f $receipts/dualfusiond ]]; then upgrade=1; fi
for i in "${!sources[@]}"; do
    if (( dry_run )); then
        preview install -D -m "${modes[i]}" -- "${sources[i]}" "${targets[i]}"
        continue
    fi
    stage_file "${targets[i]}" "${privileged[i]}"
    "${admin[@]}" install -m "${modes[i]}" -- "${sources[i]}" "$staged"
    payload=$staged
    stage_file "$(receipt "${targets[i]}")"
    digest "$payload" > "$staged"
done

committing=1
for i in "${!stages[@]}"; do
    admin=()
    if (( elevated[i] )); then admin=(sudo); fi
    "${admin[@]}" mv -fT -- "${stages[i]}/new" "${destinations[i]}"
done
udev_step systemctl daemon-reload
udev_step systemctl enable --now "$socket"
udev_step systemctl enable "$oc_service"
committing=0
reload_rules || echo 'WARNING: udev reload or trigger failed; reload rules manually and reconnect the controller.' >&2
if (( no_systemd )); then echo 'Skipping session changes. User service commands:'; fi
user_systemctl daemon-reload
if (( upgrade )); then user_systemctl try-restart "${units[@]}"; fi
user_systemctl enable --now "${units[@]}"
user_systemctl try-restart wireplumber.service || :
if (( ! no_sudo && ! dry_run )); then
    if [[ -d /lib/modules/$(uname -r)/build ]] && command -v make >/dev/null 2>&1; then
        "$scripts/install-oc-kmod.sh" || echo "WARNING: 1000 Hz kernel module build skipped; retry with $scripts/install-oc-kmod.sh" >&2
    elif [[ -f $kmod_dir/$(uname -r)/dualfusion_usb_oc.ko ]]; then
        udev_step systemctl restart "$oc_service" || :
    else
        printf 'Optional 1000 Hz USB overclock module: run %s\n' "$scripts/install-oc-kmod.sh"
    fi
fi
echo 'Reconnect the controller and reload Decky.'
