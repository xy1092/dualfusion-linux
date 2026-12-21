# T09 — SteamOS packaging

Implemented in `packaging/steamos/`. The default install is per user; the only system-wide change is the persistent udev rule and its reload.

- `70-dualfusion.rules:5–10`: uaccess/0660 for uhid, uinput and the DualSense/Edge USB and Bluetooth HID parents. See `docs/STEAMOS-INSTALL.md:42–48` for ACL recovery, optional least-privilege helper constraints and read-only USB polling checks.
- `systemd/dualfusiond.service:6–16` gives the daemon's pipe-EOF restorer time to exit. `systemd/dualfusion-overlay.service:5–16` orders the auto backend after the daemon and PipeWire.
- `common.sh:56–150`, `install-steamos.sh:16–55` and `uninstall-steamos.sh:9–47`: staging, previews, optional Decky runtime, user units and content receipts to avoid overwriting or removing edited files.
- `build-release-tarball.sh:38–71`: checks prebuilt target binaries and packages a runtime allowlist, scripts, Chinese guide and SHA256SUMS. See `docs/STEAMOS-INSTALL.md:61` for release inputs.

## Verification from the repository root

```bash
for script in packaging/steamos/*.sh; do bash -n "$script" || exit 1; done
nix shell --no-write-lock-file nixpkgs#shellcheck -c shellcheck packaging/steamos/*.sh
udevadm verify packaging/steamos/70-dualfusion.rules
packaging/steamos/test-sandbox.sh
```

All 5 scripts passed syntax and ShellCheck without diagnostics. Udev verification passed. Also ran `systemd-analyze --user --man=no --recursive-errors=no verify` with temporary HOME, private runtime and placeholder executables. The extracted test archive passed 14 checksum checks. Inspected 9 installed payload files plus receipts in a temporary HOME with spaces; uninstall left no files there.

```text
ShellCheck PASS
unit verify 0
Fixture executable: dualfusion-overlay
PASS dry-run: no home created
PASS extracted install: executable modes, payload bytes and service command
PASS upgrade + uninstall dry-run + clean removal
PASS prefix isolation, collision refusal, user edits preserved, no host commands
PASS repeatable normal package using temporary static x86_64 ELF fixtures; 15 regular files
PASS Nix-dependent ELF rejected
```

Used the existing debug daemon/CLI and built Decky frontend, with a stand-in for the absent overlay. Separately built the normal archive twice with static x86_64 ELF fixtures and compared bytes. No production archive was published: real SteamOS-compatible binaries are still required. No host service activation, sudo, hardware permission changes, SteamOS OTA, crash recovery or Gaming Mode rendering were tested.
