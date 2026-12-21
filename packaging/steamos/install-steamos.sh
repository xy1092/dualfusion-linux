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
add_file() {
    local target=$2
    if [[ -e $target || -L $target ]]; then
        owned "$target" || die "Refusing to replace an unmanaged or edited file: $target"
    fi
    [[ ! -L $receipts/${target##*/} ]] || die "Invalid receipt for $target"
    sources+=("$1")
    targets+=("$target")
    modes+=("$3")
}

for name in "${binaries[@]}"; do
    add_file "$bin_dir/$name" "$prefix/.local/bin/$name" 0755
done
for name in "${units[@]}"; do
    add_file "$base/systemd/$name" "$prefix/.config/systemd/user/$name" 0644
done
if (( decky )); then
    for name in "${plugin_files[@]}"; do
        add_file "$decky_dir/$name" "$plugin/$name" 0644
    done
fi

printf 'Installing DualFusion under %s\n' "$prefix"
if (( no_sudo )); then echo 'Skipping system-wide udev changes. Manual commands:'; fi
if (( ! no_sudo )) && [[ -e $rule_path || -L $rule_path ]] && ! owned "$rule_path"; then
    die "Refusing to replace unmanaged or edited $rule_path"
fi
run mkdir -p -- "$receipts"
udev_step install -D -m 0644 -- "$base/$rule" "$rule_path"
if (( ! no_sudo )); then record "$rule_path"; fi
reload_rules

for i in "${!sources[@]}"; do
    run install -D -m "${modes[i]}" -- "${sources[i]}" "${targets[i]}"
    record "${targets[i]}"
done
if (( no_systemd )); then echo 'Skipping session changes. User service commands:'; fi
user_systemctl daemon-reload
user_systemctl enable --now "${units[@]}"
echo 'Reconnect the controller. After an upgrade restart the user services and reload Decky.'
