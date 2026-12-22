# T20: Optional DualSense Edge (`0DF2`) Persona + Zero-Race Physical Hiding (FD Eviction) + SteamOS Privileged Helper

## Core Directive
Follow the user's explicit coding philosophy: **direct, clean, zero bloated defensive programming** ("不要做太多防御性编程，可以直达目标就直达目标，或者看看原版怎么处理"). Keep implementations tight, idiomatic, and directly verified by automated tests.

---

## Goal 1: Optional DualSense Edge (`054c:0df2`) Persona (`edge_persona`)
Some users mod standard DualSense (`054c:0ce6`) controllers with back-paddle kits or want to map chords / touchpad split-click / swipes / buttons to native DualSense Edge (`054c:0df2`) back paddles (`PADDLE_L`, `PADDLE_R`) and `FN_L`, `FN_R` buttons.

### Required Changes
1. **Profile & IPC Schema (`crates/dualfusion-core/src/profiles.rs`, `crates/dualfusion-ipc/src/lib.rs`, `crates/dualfusion-daemon/src/control.rs`)**:
   - Add `#[serde(default)] pub edge_persona: bool` to `Profile` (default `false`; preserve across `ProfilePatch` and JSON import/export).
   - Add `#[serde(default)] pub edge_persona: bool` and `#[serde(default)] pub isolation_degraded: bool` to `DaemonStateSnapshot` (populate from active profile's `edge_persona` and `self.diag.isolation_degraded` in `control.rs`).
2. **UHID & Endpoint Reconfiguration (`crates/dualfusion-daemon/src/linux/uhid_out.rs`, `crates/dualfusion-daemon/src/devices.rs`, `crates/dualfusion-daemon/src/worker.rs`)**:
   - Update `Uhid::create(device: &Device, ds4: bool, force_edge: bool)`:
     - `let pad = if ds4 { Pad::Ds4 } else if force_edge || device.id.model == ControllerModel::DualSenseEdge { Pad::Edge } else { Pad::Ds5 };`
     - **Important**: When `pad == Pad::Edge && device.id.model != ControllerModel::DualSenseEdge`, do NOT reuse the `0x0ce6` physical USB HID descriptor or `0x0ce6` `feature(0x20)` firmware blob — use `pad.descriptor()` and `firmware: None` (synthetic `0x20` reply) so `hid-playstation` and Steam Input enumerate a clean, authentic `054c:0df2` DualSense Edge.
   - Include `edge_persona` in `EndpointConfig`'s tuple `(OutputMode, bool /* edge_persona */, bool /* hide */, bool /* pointer */)` in `devices.rs` and pass `p.edge_persona` from `worker.rs` into `dev.configure(...)`, tearing down and recreating `self.sony` immediately when `edge_persona` changes in `VirtualDs5` mode.
   - Note: `uhid_out::pack_input` (`special & 0xf7`) already packs `FN_L` (bit 20), `FN_R` (bit 21), `PADDLE_L` (bit 22), `PADDLE_R` (bit 23) into byte 10 (`0x10..0x80`). Add a unit test in `uhid_out.rs` proving that forced `Pad::Edge` on a simulated `DualSense` (`0x0ce6`) uses `DUALSENSE_EDGE_PID` (`0x0df2`) and emits `FN_L/FN_R/PADDLE_L/PADDLE_R` bits accurately.
3. **CLI & Frontends (`crates/dualfusion-cli/src/main.rs`, `ui/inir-plugin/`, `ui/steamos-decky/`)**:
   - **CLI**: Support `--edge-persona <true|false>` in `dualfusionctl profile patch` (or `dualfusionctl edge-persona <on|off>`).
   - **iNiR (`ui/inir-plugin/`)**:
     - In `components/Modes.js`: add Edge bits `[22, 23, 20, 21]` (`左背键`, `右背键`, `Fn左`, `Fn右`) to `targets` so they are selectable as output targets in `MappingDrawer.qml` (button layers, Two-Key Chords, and 4-way Touchpad Swipes)!
     - In `components/MappingDrawer.qml` (and/or `FeelDrawer.qml`): add a clear toggle pill/row **"伪装为 DualSense Edge (0DF2)"** (`service.patchProfile({ edge_persona: !profile.edge_persona }, profile.id)`) with concise hint explaining it enumerates Virtual DS5 as Edge and enables native back-paddle/Fn outputs.
     - In `Panel.qml`:
       - When `effective_mode === "virtual_ds5"` and `(stateData?.edge_persona || stateData?.model === "dualsense_edge")`, reflect `DSE` / `虚拟 Edge` in the status label if appropriate.
       - Update the Hide Physical `Pill` text to also distinguish `stateData?.isolation_degraded`:
         - `!active` -> `🛡 隐藏手柄` / `🛡 Hide pad`
         - `effective_mode === "direct"` -> `🛡 隐藏待命（直连）` / `🛡 Standby (Direct)`
         - `isolation_degraded` -> `🛡 部分隐藏（仅 evdev）` / `🛡 Partial (evdev)`
         - otherwise -> `🛡 已隐藏` / `🛡 Hidden`
   - **SteamOS Decky (`ui/steamos-decky/`)**:
     - Update `Snapshot`, `Profile`, `ProfilePatch` types in `src/bridge.ts` (`edge_persona?: boolean`, `isolation_degraded?: boolean`).
     - In `src/components/AxesFeelPanel.tsx` (or `ModeSelector.tsx`): add a `ToggleField` **"Emulate DualSense Edge (0DF2)"** (`description="Expose Virtual DS5 as DualSense Edge for modded paddles & Edge bindings."`) patching `{ edge_persona }`.
     - In `src/components/ModeSelector.tsx`: update `Hide physical controller` description dynamically when `state.hide_physical && state.isolation_degraded` to note partial `evdev`-only isolation.

---

## Goal 2: Zero-Race Physical Hiding (Evicting Pre-Existing Open `hidraw` FDs) + SteamOS Privileged Helper (No Rootfs Unlock)

### Architecture: Unified Zero-Dependency C Helper (`packaging/helper/dualfusion-priv-helper.c`)
Replace inline C strings with a single audited, zero-external-dependency C file at `packaging/helper/dualfusion-priv-helper.c` (using standard Linux kernel UAPI `<sys/xattr.h>` `"system.posix_acl_access"`, `<sys/inotify.h>`, `<sys/socket.h>`, `<linux/hidraw.h>`, `<poll.h>` — **no `libacl` link dependency needed**, compiles statically with musl on NixOS and with gcc/clang on Ubuntu 24.04 for SteamOS!):

1. **Entrypoints (preserving NixOS `D1` decoupling between `enableHidHideAcl` and `enableRuntimeOverclockHelper`)**:
   - **CLI Poll Mode (`dualfusion-poll-helper 0|1`)**:
     - When `argc == 2` and `argv[1]` is `"0"` or `"1"` (rejected if `argv[0]` ends with `dualfusion-acl-helper`!): writes `/sys/module/usbhid/parameters/jspoll` and unbinds/rebinds connected Sony USB HID interfaces (`bInterfaceClass == "03"`, `idVendor == "054c"`, `idProduct` in `{"0ce6", "0df2"}`), identical to existing `pollSource`.
   - **Socket Mode (`--socket` on `fd 0` `AF_UNIX` `SOCK_STREAM`)**:
     - Works both via `UnixStream::pair()` + `fork/exec` `/run/wrappers/bin/dualfusion-acl-helper --socket` on NixOS AND via `systemd` socket activation `/run/dualfusion/priv.sock` (`Accept=yes`) on SteamOS!
     - Reads unforgeable caller `struct ucred cred` via `getsockopt(0, SOL_SOCKET, SO_PEERCRED, ...)`.
     - Reads one newline-terminated command (`<= 64` bytes) + optional `SCM_RIGHTS` fd via `recvmsg`:
       1. **`"poll 0\n"` / `"poll 1\n"`**:
          - Rejected (`exit(2)`) if `argv[0]` ends with `dualfusion-acl-helper` (enforces NixOS `D1` separation).
          - Requires `cred.uid == getuid()` OR (`cred.uid >= 1000` and `/run/systemd/users/<cred.uid>` exists).
          - Applies `jspoll` + Sony USB HID rebind, writes `"OK\n"` (or `"ERR\n"`), exits `0`/`1`.
       2. **`"isolate\n"`** (receives 1 `SCM_RIGHTS` `dev_fd`):
          - Verifies `dev_fd` is an open `O_RDWR` char device whose `/sys/dev/char/<maj>:<min>/subsystem` ends in `/hidraw`, `HIDIOCGRAWPHYS` does NOT start with `"dualfusion/"`, and `HIDIOCGRAWINFO` is bus `3` (USB) or `5` (BT), vendor `0x054c`, product `0x0ce6` or `0x0df2`.
          - Reads `"system.posix_acl_access"` xattr on `dev_fd` (or synthesizes a valid sorted 5-entry POSIX ACL xattr from `fstat(dev_fd).st_mode` if no xattr exists yet), saves the original xattr state, clamps `ACL_USER` for `cred.uid` to `0` (`---`) via `fsetxattr`, and sets up `inotify` (`IN_ATTRIB`) on `/proc/self/fd/<dev_fd>` (or resolved `/dev/hidrawN`).
          - Writes `"OK\n"` to `fd 0`.
          - Enters lease `poll()` loop on `{fd 0, inotify_fd}`:
            - On `IN_ATTRIB`: if `udevd`/`logind` (`uaccess` / VT switch) re-granted `ACL_USER` `cred.uid` non-zero perms on `dev_fd`, updates saved restore state to `rw-` (`0x06`) and immediately re-clamps `cred.uid` to `0` (`---`)!
            - On `fd 0` `EOF` / `POLLHUP` (daemon un-hid, disconnected, or `SIGKILL`ed): restores original `"system.posix_acl_access"` (`user:<cred.uid>:rw-` if `uaccess` was present, or `fremovexattr` if none existed), closes fds, exits `0`.
       3. **`"rebind_isolate\n"`** (receives 1 `SCM_RIGHTS` `old_fd`, used when an external process like Steam already holds `/dev/hidrawX` open!):
          - Performs the same strict physical Sony `controller(old_fd)` validation.
          - Resolves `/sys/dev/char/<maj>:<min>/device` -> `realpath` -> validates HID device directory under `/sys/bus/hid/devices/<hid_id>` (`000[35]:054C:0(CE6|DF2).*`) and its `<hid_dir>/driver` (`playstation` or `hid-generic`).
          - Closes `old_fd`, writes `<hid_id>` to `<driver>/unbind`, then writes `<hid_id>` to `<driver>/bind` — **immediately invalidating (`ENODEV`) every pre-existing `hidraw` & `evdev` fd held by Steam or games without dropping Bluetooth baseband or USB power!**
          - Locates the new `hidraw*` under `<hid_dir>/hidraw/` (retrying briefly up to 200ms if needed), opens `/dev/<hidraw_name>` (`O_RDWR | O_NONBLOCK | O_CLOEXEC`), re-verifies `controller(new_fd)`.
          - Immediately clamps `ACL_USER` `cred.uid` to `0` (`---`) on `new_fd` AND watches `/dev/<hidraw_name>` via `inotify` (`IN_ATTRIB`), waiting briefly (e.g. up to 80ms or first `uaccess` `IN_ATTRIB` re-clamp) so initial udev `uaccess` is caught before replying, then sends `"OK\n"` + `new_fd` back to `dualfusiond` via `SCM_RIGHTS`!
          - Continues running the same `{fd 0, inotify_fd}` lease loop until `fd 0` `EOF`, restoring `user:<cred.uid>:rw-` on `EOF`!

2. **Daemon Integration (`crates/dualfusion-daemon/src/linux/hidhide.rs`, `hidraw.rs`, `devices.rs`, `overclock.rs`, `control.rs`)**:
   - In `hidhide.rs`:
     - Add `has_external_holders(file: &File) -> bool`: scans `/proc/<pid>/fd` for `pid != std::process::id()`, comparing `fs::metadata` `is_char_device() && meta.rdev() == target_rdev`.
     - Implement `PrivHelperController` connecting either to `/run/wrappers/bin/dualfusion-acl-helper --socket` (via `UnixStream::pair()`, `process_group(0)`, blocking `SIGINT`/`SIGTERM` in child) OR `/run/dualfusion/priv.sock` (SteamOS), falling back to legacy `setfacl` if neither exists.
     - In `Devices::configure` (`devices.rs`): when acquiring isolation (`mode != Direct && hide && !diag.virtual_failed`):
       - Check `has_external_holders(&self.physical.file)`.
       - If `true` and `PrivHelperController` is available: stop `self.physical.bt` if Bluetooth, call `rebind_isolate(&self.physical.file)` to get `(new_file, lease)`, replace `self.physical` via `self.physical.replace_rebound(new_file, &self.audio)` (which updates `file` + `parent`, re-reads Feature `0x05` calibration, and restarts `BtThread` if Bluetooth!), and then `EVIOCGRAB` the new `evdev` nodes!
       - If `false`: take the 0ms fast path (`EVIOCGRAB` + `"isolate\n"` lease on `self.physical.file`, zero driver cycle!).
   - In `overclock.rs`:
     - Support toggling USB 1000Hz via `/run/dualfusion/priv.sock` (`"poll 1\n"` / `"poll 0\n"`) in addition to `/run/wrappers/bin/dualfusion-poll-helper`, direct writable sysfs, and `pkexec`, so `can_toggle` is `true` and 1-click 1000Hz works out of the box on SteamOS!
   - In `control.rs` (`system_health`):
     - `acl_helper_present` is `true` when EITHER `/run/wrappers/bin/dualfusion-acl-helper` is executable OR `/run/dualfusion/priv.sock` is connectable/accessible!

3. **NixOS & SteamOS Packaging (`nix/package.nix`, `nix/nixos-module.nix`, `packaging/steamos/*`, `.github/workflows/{ci,release-steamos}.yml`)**:
   - **`nix/package.nix` & `nix/nixos-module.nix`**:
     - Compile `packaging/helper/dualfusion-priv-helper.c` statically (`pkgsStatic.stdenv`, `-Os -static -Wall -Wextra -Werror`) — zero `libacl` needed in `daemon`!
     - Install as `$out/bin/dualfusion-acl-helper` and `$out/libexec/dualfusion-poll-helper` (or symlink/copy).
     - In `nix/nixos-module.nix`: update `security.wrappers.dualfusion-acl-helper` capabilities to `"cap_fowner,cap_dac_override+ep"` (so `enableHidHideAcl` can perform both xattr ACL clamp and HID hot-rebind eviction), while keeping `security.wrappers.dualfusion-poll-helper` at `"cap_dac_override+ep"` under `enableRuntimeOverclockHelper`. Keep all NixOS option names unchanged!
   - **SteamOS Bundle (`packaging/steamos/`)**:
     - Add `packaging/steamos/systemd-system/dualfusion-priv.socket` (`ListenStream=/run/dualfusion/priv.sock`, `Accept=yes`, `SocketMode=0666`) and `packaging/steamos/systemd-system/dualfusion-priv@.service` (`ExecStart=/var/lib/dualfusion/bin/dualfusion-priv-helper --socket`, `User=root`, `NoNewPrivileges=yes`, `CapabilityBoundingSet=CAP_FOWNER CAP_DAC_OVERRIDE`, `AmbientCapabilities=CAP_FOWNER CAP_DAC_OVERRIDE`, `PrivateNetwork=yes`, `PrivateTmp=yes`, `ProtectHome=yes`).
     - Update `common.sh`, `build-release-tarball.sh`, `install-steamos.sh`, `uninstall-steamos.sh`, `test-sandbox.sh`, and `STEAMOS-INSTALL.md`:
       - Bundle includes `bin/dualfusion-priv-helper` (built in `ci.yml` and `release-steamos.yml` via `cc -O2 -Wall -Wextra -Werror packaging/helper/dualfusion-priv-helper.c -o target/release/dualfusion-priv-helper`, and in debug/test if needed) and `systemd-system/dualfusion-priv.{socket,@.service}`.
       - When `! no_sudo` (real SteamOS install without `steamos-readonly disable`): transactionally installs `/var/lib/dualfusion/bin/dualfusion-priv-helper` (`0755`, `root:root`), `/etc/systemd/system/dualfusion-priv.socket`, `/etc/systemd/system/dualfusion-priv@.service` with receipts, runs `sudo systemctl daemon-reload && sudo systemctl enable --now dualfusion-priv.socket`.
       - `uninstall-steamos.sh` cleanly disables/stops `dualfusion-priv.socket`, removes receipt-verified system files and `/var/lib/dualfusion` directories when `! no_sudo`, and prints manual cleanup commands under `--no-sudo`.
       - `--prefix` / `--no-sudo` / `test-sandbox.sh` continues to pass 100% unprivileged with zero host mutations, plus adds sandbox tests verifying the new system unit & helper staging/dry-run/uninstall paths!

---

## Verification Gate (Must All Pass Cleanly)
1. `cc -O2 -Wall -Wextra -Werror packaging/helper/dualfusion-priv-helper.c -o /tmp/dualfusion-priv-helper` ( plus POSIX ACL xattr unit test on a tmpfs temp file!)
2. `cargo fmt --all -- --check`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo test --workspace`
5. `./ui/inir-plugin/tests/check-qml.sh` and `./ui/inir-plugin/tests/check-qml.sh --full-load` and `python3 ./ui/inir-plugin/tests/check-ipc.py --mock`
6. `python3 -m unittest discover -s ui/steamos-decky/tests -v` and `npm --prefix ui/steamos-decky run typecheck && npm --prefix ui/steamos-decky run build && npm --prefix ui/steamos-decky test`
7. `shellcheck packaging/steamos/*.sh && ./packaging/steamos/test-sandbox.sh`
8. Write a concise summary of changes and test results to `docs/tasks/T20-report.md`.
