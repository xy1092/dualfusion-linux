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
export PATH="$work/tools:$PATH"

# Any accidental host operation fails even if the caller ignores its exit code.
for tool in sudo systemctl udevadm; do
    printf '#!/usr/bin/env bash\ntouch %q\nexit 99\n' "$XDG_RUNTIME_DIR/host-action" > "$work/tools/$tool"
    chmod +x "$work/tools/$tool"
done

for file in "${binaries[@]}"; do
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
grep -q 'systemctl --user enable --now' plan
[[ ! -e $HOME ]]
echo 'PASS dry-run: no home created'

"$install_cmd" --no-sudo --with-decky > install.log
grep -q 'Skipping system-wide' install.log
grep -q 'Skipping session' install.log
verify_home() {
    local file
    for file in "${binaries[@]}"; do
        [[ -x $HOME/.local/bin/$file ]]
        cmp -- "$work/bin/$file" "$HOME/.local/bin/$file"
    done
    for file in "${units[@]}"; do
        cmp -- "$base/systemd/$file" "$HOME/.config/systemd/user/$file"
    done
    for file in "${plugin_files[@]}"; do cmp -- "$work/decky/$file" "$plugin/$file"; done
    grep -Fxq 'ExecStart=%h/.local/bin/dualfusion-overlay --backend auto' \
        "$HOME/.config/systemd/user/dualfusion-overlay.service"
}
verify_home
find "$HOME" -type f -printf '%m %P\n' | sort
echo 'PASS extracted install: executable modes, payload bytes and service command'

# Existing Decky is auto-detected. Upgrade and uninstall dry-run are harmless.
"$install_cmd" --prefix "$HOME" > upgrade.log
"$uninstall_cmd" --dry-run --no-sudo > uninstall.plan
verify_home
"$uninstall_cmd" --no-sudo > uninstall.log
[[ ! -e $plugin && ! -e $HOME/.local/share/dualfusion-steamos ]]
[[ -z $(find "$HOME" -type f -print -quit) ]]
echo 'PASS upgrade + uninstall dry-run + clean removal'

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
"$uninstall_cmd" --prefix "$stage" > preserve.log
grep -Fxq 'local edit' "$stage/.config/systemd/user/dualfusiond.service"
grep -Fxq 'user profile' "$stage/.config/dualfusion/profile"
[[ ! -e $stage/.local/bin/dualfusiond && ! -e $XDG_RUNTIME_DIR/host-action ]]
echo 'PASS prefix isolation, collision refusal, user edits preserved, no host commands'
