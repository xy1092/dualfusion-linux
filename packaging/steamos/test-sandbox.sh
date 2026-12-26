#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
set -euo pipefail
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
init_paths

work=$(mktemp -d -- "$base/.test-steamos.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
export HOME="$work/test home" XDG_RUNTIME_DIR="$work/runtime"
export XDG_CONFIG_HOME="$HOME/.config" XDG_STATE_HOME="$HOME/.local/state"
export XDG_CACHE_HOME="$HOME/.cache" XDG_DATA_HOME="$HOME/.local/share"
mkdir -p -- "$work"/{tools,bin,decky/dist} "$XDG_RUNTIME_DIR"
unset DBUS_SESSION_BUS_ADDRESS
export LC_ALL=C
export PATH="$work/tools:$PATH"

# Any accidental host operation fails even if the caller ignores its exit code.
for tool in sudo systemctl udevadm; do
    printf '#!/usr/bin/env bash\ntouch %q\nexit 99\n' "$XDG_RUNTIME_DIR/host-action" > "$work/tools/$tool"
    chmod +x "$work/tools/$tool"
done

for file in "${binaries[@]}" "$helper"; do
    if [[ -x $base/../../target/debug/$file ]]; then
        install -m755 -- "$base/../../target/debug/$file" "$work/bin/$file"
    else
        printf 'Fixture executable: %s\n' "$file"
        printf '%s\n' '#!/usr/bin/env bash' 'exit 0' > "$work/bin/$file"
        chmod +x "$work/bin/$file"
    fi
done
for file in "${plugin_files[@]}"; do
    if [[ $file == dist/index.js && ! -s $decky_dir/$file ]]; then
        echo 'Fixture frontend: dist/index.js'
        printf 'export default () => ({});\n' > "$work/decky/$file"
    else
        install -m644 -- "$decky_dir/$file" "$work/decky/$file"
    fi
done

archive=$work/dualfusion-steamos-x86_64.tar.gz
"$base/build-release-tarball.sh" --test-bundle --bin-dir "$work/bin" \
    --decky-dir "$work/decky" --output "$archive"
tar -xzf "$archive" -C "$work"
bundle=$work/dualfusion-steamos-x86_64
[[ -s $bundle/TEST-ONLY ]]
(cd -- "$bundle" && sha256sum -c SHA256SUMS)
cd -- "$work"
install_cmd=$bundle/install-steamos.sh
uninstall_cmd=$bundle/uninstall-steamos.sh
plugin=$HOME/homebrew/plugins/DualFusion

"$install_cmd" --with-decky --no-sudo --dry-run > plan
grep -q 'sudo install' plan
grep -Fq "$helper_dir/$helper" plan
grep -Fq "$system_dir/dualfusion-priv@.service" plan
grep -Fq "sudo systemctl enable --now $socket" plan
grep -q 'systemctl --user enable --now' plan
[[ ! -e $HOME ]]
echo 'PASS dry-run: no home created'

"$install_cmd" --no-sudo --with-decky > install.log
grep -q 'Skipping system-wide' install.log
grep -q 'Skipping session' install.log
verify_home() {
    local file saved="$HOME/.local/share/dualfusion-steamos/scripts"
    cmp -- "$work/bin/$helper" "$saved/$helper"
    [[ -x $saved/$helper && ! -e $HOME/.local/bin/$helper ]]
    for file in "${kmod_files[@]}"; do cmp -- "$kmod_src/$file" "$saved/kmod/$file"; done
    for file in "${system_units[@]}"; do cmp -- "$base/systemd-system/$file" "$saved/$file"; done
    for file in "${binaries[@]}"; do
        [[ -x $HOME/.local/bin/$file ]]
        cmp -- "$work/bin/$file" "$HOME/.local/bin/$file"
    done
    for file in "${units[@]}"; do
        cmp -- "$base/systemd/$file" "$HOME/.config/systemd/user/$file"
    done
    cmp -- "$base/wireplumber/$wireplumber_rule" "$HOME/.config/wireplumber/wireplumber.conf.d/$wireplumber_rule"
    for file in "${plugin_files[@]}"; do cmp -- "$work/decky/$file" "$plugin/$file"; done
    grep -Fxq 'ExecStart=%h/.local/bin/dualfusion-overlay --backend auto' \
        "$HOME/.config/systemd/user/dualfusion-overlay.service"
}
verify_home
find "$HOME" -type f -printf '%m %P\n' | sort
echo 'PASS extracted install: executable modes, payload bytes and service command'

# Interrupt a commit after the first binary and receipt were replaced.
# Both must roll back, and the next upgrade must still pass preflight.
real_mv=$(command -v mv)
export real_mv
cat > "$work/tools/mv" <<'EOF'
#!/usr/bin/env bash
if [[ ${!#} == "$HOME/.local/bin/dualfusionctl" ]]; then exit 77; fi
exec "$real_mv" "$@"
EOF
chmod +x "$work/tools/mv"
printf 'different binary\n' > "$bundle/bin/dualfusiond"
if "$install_cmd" --prefix "$HOME" > interrupted.log 2>&1; then die 'Ignored rename failure'; fi
verify_home
[[ -z $(find "$HOME" -name '.dualfusion.*' -print -quit) ]]
rm -- "$work/tools/mv"
install -m755 -- "$work/bin/dualfusiond" "$bundle/bin/dualfusiond"
echo 'PASS failed upgrade restores existing binaries and receipts'

# Existing Decky is auto-detected. Upgrade and uninstall dry-run are harmless.
# Fail only the reload in the extracted fixture. A successful trigger must
# not mask the error, and the service restart must still be scheduled.
cat >> "$bundle/common.sh" <<'EOF'
udev_step() { [[ $* != 'udevadm control --reload-rules' ]]; }
EOF
"$install_cmd" --prefix "$HOME" > upgrade.log 2>&1
cp -- "$base/common.sh" "$bundle/common.sh"
grep -Fq 'WARNING: udev reload' upgrade.log
grep -Fq 'systemctl --user try-restart dualfusiond.service dualfusion-overlay.service' upgrade.log
"$uninstall_cmd" --dry-run --no-sudo > uninstall.plan
grep -Fq "sudo systemctl disable --now $socket" uninstall.plan
grep -Fq "$helper_dir/$helper" uninstall.plan
grep -Fq "$system_dir/dualfusion-priv@.service" uninstall.plan
verify_home
"$uninstall_cmd" --no-sudo > uninstall.log
[[ ! -e $plugin && ! -e $HOME/.local/share/dualfusion-steamos ]]
[[ -z $(find "$HOME" -type f -print -quit) ]]
echo 'PASS upgrade + uninstall dry-run + clean removal'

# Run the system transaction against an extracted fixture, never host paths.
# The fake sudo only allows file operations beneath the disposable root.
export fake_root=$work/root
cat >> "$bundle/common.sh" <<'EOF'
parse_fixture() {
    no_sudo=0
    rule_path=$fake_root/etc/udev/rules.d/$rule
    helper_dir=$fake_root/var/lib/dualfusion/bin
    kmod_dir=$fake_root/var/lib/dualfusion/kmod
    system_dir=$fake_root/etc/systemd/system
}
sudo() {
    case $1 in
        systemctl|udevadm)
            echo "$*"
            [[ ${fail_enable:-0} != 1 || $2 != enable ]]
            return ;;
        mkdir|mktemp|chmod|ln|install|mv|rm|rmdir) [[ ${!#} == "$fake_root/"* ]] || exit 98 ;;
        *) exit 99 ;;
    esac
    command "$@"
}
EOF
for cmd in "$install_cmd" "$uninstall_cmd"; do
    sed -i '/^parse_home_options /a parse_fixture' "$cmd"
done
if fail_enable=1 "$install_cmd" --prefix "$HOME" > rollback.log; then die 'Ignored socket activation failure'; fi
grep -Fq "systemctl disable --now $socket" rollback.log
[[ -z $(find "$fake_root" -type f -print -quit) && ! -e $HOME/.local/bin/dualfusiond ]]
echo 'PASS failed activation rolls back system files, user files and receipts'
"$install_cmd" --prefix "$HOME" > system.log
grep -Fq "systemctl enable --now $socket" system.log
cmp "$work/bin/$helper" "$fake_root$helper_dir/$helper"
for file in "${system_units[@]}"; do cmp "$base/systemd-system/$file" "$fake_root$system_dir/$file"; done
echo 'local edit' >> "$fake_root$system_dir/dualfusion-priv@.service"
"$uninstall_cmd" --prefix "$HOME" > system-uninstall.log
grep -Fq "systemctl disable --now $socket" system-uninstall.log
[[ ! -e $fake_root/var/lib/dualfusion && ! -e $fake_root$system_dir/$socket ]]
grep -Fxq 'local edit' "$fake_root$system_dir/dualfusion-priv@.service"
[[ ! -e $XDG_RUNTIME_DIR/host-action ]]
tar -xzf "$archive" -C "$work"
echo 'PASS system staging, socket activation plan, receipt-verified removal and edit preservation'

# Exercise an independent prefix, a preflight conflict and a local modification.
stage=$work/stage
mkdir -p -- "$stage/.local/bin" "$stage/.config/dualfusion"
echo 'user profile' > "$stage/.config/dualfusion/profile"
echo 'unmanaged' > "$stage/.local/bin/dualfusionctl"
if "$install_cmd" --prefix "$stage" > conflict.log 2>&1; then die 'Ignored file conflict'; fi
grep -Fxq 'unmanaged' "$stage/.local/bin/dualfusionctl"
[[ ! -e $stage/.local/bin/dualfusiond ]]
mv -- "$stage/.local/bin/dualfusionctl" "$stage/other-tool"
"$install_cmd" --prefix "$stage" > stage.log
[[ ! -e $stage/homebrew ]]
echo 'local edit' >> "$stage/.config/systemd/user/dualfusiond.service"
"$uninstall_cmd" --prefix "$stage" > preserve.log 2>&1
grep -q 'WARNING: retaining modified unit .*dualfusiond.service but removing' preserve.log
grep -Fxq 'local edit' "$stage/.config/systemd/user/dualfusiond.service"
grep -Fxq 'user profile' "$stage/.config/dualfusion/profile"
[[ ! -e $stage/.local/bin/dualfusiond && ! -e $XDG_RUNTIME_DIR/host-action ]]
echo 'PASS prefix isolation, collision refusal, user edits preserved, no host commands'

# Check both bootstrap paths without network or a real login session.
boot=$work/bootstrap
bootstrap() { "$base/bootstrap.sh" --prefix "$boot" "$@" > bootstrap.log 2>&1; }
reject() {
    if bootstrap "$@"; then die "Bootstrap accepted invalid checksum: $*"; fi
    [[ ! -e $boot ]]
}
reject --archive "$archive"
grep -q 'Missing external' bootstrap.log
printf '%064d  archive\n' 0 > "$archive.sha256"
reject --archive "$archive" --allow-unverified
grep -q 'FAILED' bootstrap.log
printf 'bad digest\n' > "$archive.sha256"
reject --archive "$archive"
grep -q 'Invalid external' bootstrap.log

export FIXTURE_ARCHIVE=$archive
cat > "$work/tools/curl" <<'EOF'
#!/usr/bin/env bash
while [[ $1 != -o ]]; do shift; done
if [[ ${!#} == *.sha256 ]]; then
    echo partial > "$2"
    exit 22
fi
cp -- "$FIXTURE_ARCHIVE" "$2"
EOF
chmod +x "$work/tools/curl"
reject
grep -q 'Missing external' bootstrap.log
bootstrap --allow-unverified --dry-run
grep -q 'WARNING: missing external' bootstrap.log
[[ ! -e $boot ]]
echo 'PASS missing local/remote, malformed and mismatched SHA256, explicit opt-out'

sha256sum -- "$archive" > "$archive.sha256"
bootstrap --archive "$archive" --with-decky
receipts=$boot/.local/share/dualfusion-steamos
grep -Fq 'scripts/uninstall-steamos.sh' bootstrap.log
for name in "${script_files[@]}"; do
    [[ $(digest "$receipts/scripts/$name") == "$(<"$receipts/script.$name")" ]]
done
"$receipts/scripts/uninstall-steamos.sh" --prefix "$boot" > bootstrap-uninstall.log
[[ ! -e $receipts && ! -e $XDG_RUNTIME_DIR/host-action ]]
[[ -z $(find "$boot" -type f -print -quit) ]]
echo 'PASS verified bootstrap and self-uninstall remove scripts and receipts'

# Older installers exit successfully without saving a local uninstaller.
printf '%s\n' '#!/usr/bin/env bash' 'exit 0' > "$install_cmd"
(cd -- "$bundle" && sha256sum install-steamos.sh > SHA256SUMS)
tar -czf legacy.tar.gz dualfusion-steamos-x86_64/{install-steamos.sh,SHA256SUMS}
sha256sum legacy.tar.gz > legacy.tar.gz.sha256
bootstrap --archive legacy.tar.gz
grep -Fq 'extract the same release' bootstrap.log
if grep -Fq 'scripts/uninstall-steamos.sh' bootstrap.log; then die 'Advertised missing script'; fi
echo 'PASS legacy bundle does not advertise a missing uninstaller'
