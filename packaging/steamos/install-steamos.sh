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
    local stamp
    stamp=$(receipt "$target")
    [[ ! -L $stamp && ( ! -e $stamp || -f $stamp ) ]] || die "Invalid receipt for $target"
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
for name in "${script_files[@]}"; do
    mode=0755
    if [[ $name == "$rule" ]]; then mode=0644; fi
    add_file "$base/$name" "$scripts/$name" "$mode"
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
# Every rename stays in its destination directory, even when Decky or
# .config lives on a separate filesystem. Keep the old inode for rollback.
stages=()
destinations=()
committing=0
rule_tmp=
stage_file() {
    local dest=$1 dir tmp
    dir=${dest%/*}
    mkdir -p -- "$dir"
    tmp=$(mktemp -d -- "$dir/.dualfusion.XXXXXXXX")
    stages+=("$tmp")
    destinations+=("$dest")
    if [[ -f $dest ]]; then ln -T -- "$dest" "$tmp/old"; fi
    staged=$tmp/new
}

cleanup() {
    local i dir dest
    # A signal can arrive just after the final rule rename. In that case
    # the new receipts must stay with the already committed rule.
    if [[ -n $rule_tmp && ! -e $rule_tmp ]] && owned "$rule_path"; then committing=0; fi
    for i in "${!stages[@]}"; do
        dir=${stages[i]}
        dest=${destinations[i]}
        if (( committing )) && [[ ! -e $dir/new ]]; then
            if [[ -f $dir/old ]]; then
                mv -fT -- "$dir/old" "$dest" || {
                    printf 'Rollback failed; recover %s from %s/old\n' "$dest" "$dir" >&2
                    continue
                }
            else
                rm -f -- "$dest"
            fi
        fi
        rm -rf -- "$dir"
    done
    if [[ -n $rule_tmp ]]; then sudo rm -f -- "$rule_tmp"; fi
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
    stage_file "${targets[i]}"
    install -m "${modes[i]}" -- "${sources[i]}" "$staged"
    payload=$staged
    stage_file "$(receipt "${targets[i]}")"
    digest "$payload" > "$staged"
done

if (( no_sudo || dry_run )); then
    udev_step install -D -m 0644 -- "$base/$rule" "$rule_path"
else
    stage_file "$receipts/$rule"
    digest "$base/$rule" > "$staged"
    sudo mkdir -p -- "${rule_path%/*}"
    rule_tmp=$(sudo mktemp -- "${rule_path%/*}/.dualfusion.XXXXXXXX")
    sudo install -m 0644 -- "$base/$rule" "$rule_tmp"
fi

committing=1
for i in "${!stages[@]}"; do
    mv -fT -- "${stages[i]}/new" "${destinations[i]}"
done
if [[ -n $rule_tmp ]]; then
    sudo mv -fT -- "$rule_tmp" "$rule_path"
fi
committing=0
rule_tmp=
reload_rules || echo 'WARNING: udev reload or trigger failed; reload rules manually and reconnect the controller.' >&2
if (( no_systemd )); then echo 'Skipping session changes. User service commands:'; fi
user_systemctl daemon-reload
if (( upgrade )); then user_systemctl try-restart "${units[@]}"; fi
user_systemctl enable --now "${units[@]}"
echo 'Reconnect the controller and reload Decky.'
