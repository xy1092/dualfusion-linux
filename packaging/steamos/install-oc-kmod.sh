#!/usr/bin/env bash
# Build and/or install the DualFusion 1000 Hz USB overclock kernel module under
# /var/lib/dualfusion/kmod/<kernel>/ without modifying read-only /usr or /lib/modules.
# shellcheck source-path=SCRIPTDIR
set -euo pipefail
# shellcheck source=common.sh
source "$(dirname -- "$0")/common.sh"
init_paths

krel=$(uname -r)
kdir=
prebuilt=
oc_default=1
uninstall_kmod=0
dry_run=0
no_sudo=0

while (($#)); do
    case $1 in
        --kdir) need_value "$@"; kdir=$2; shift ;;
        --prebuilt) need_value "$@"; prebuilt=$2; shift ;;
        --kernel) need_value "$@"; krel=$2; shift ;;
        --overclock)
            need_value "$@"
            [[ $2 == 0 || $2 == 1 ]] || die '--overclock must be 0 or 1'
            oc_default=$2
            shift ;;
        --uninstall) uninstall_kmod=1 ;;
        --dry-run) dry_run=1 ;;
        --no-sudo) no_sudo=1 ;;
        -h|--help)
            printf '%s\n' \
                "Usage: $0 [--kdir DIR | --prebuilt FILE.ko] [--kernel REL] [--overclock 0|1] [--uninstall] [--dry-run] [--no-sudo]" \
                '  Installs dualfusion_usb_oc.ko into /var/lib/dualfusion/kmod/<kernel>/ (no rootfs unlock needed).' \
                '  --kdir DIR        Kernel headers build dir (default: /lib/modules/<kernel>/build)' \
                '  --prebuilt FILE   Install a prebuilt dualfusion_usb_oc.ko matching <kernel>' \
                '  --overclock 0|1   Initial overclock state on module load (default: 1)' \
                '  --uninstall       Unload module and remove /var/lib/dualfusion/kmod'
            exit 0 ;;
        *) die "Unknown option: $1 (see --help)" ;;
    esac
    shift
done

[[ $krel != */* && $krel != *..* && -n $krel ]] || die "Invalid kernel release: $krel"
if (( no_sudo )); then echo 'Skipping system changes. Manual commands:'; fi

if (( uninstall_kmod )); then
    if [[ -d /sys/module/dualfusion_usb_oc ]]; then
        udev_step rmmod dualfusion_usb_oc || :
    fi
    if [[ -f $system_dir/$oc_service ]]; then
        udev_step systemctl disable --now "$oc_service" || :
    fi
    udev_step rm -rf -- "$kmod_dir"
    echo 'Removed DualFusion USB 1000 Hz kernel module.'
    exit 0
fi

target=$kmod_dir/$krel/dualfusion_usb_oc.ko
work=$(mktemp -d -- "${TMPDIR:-/tmp}/.dualfusion-kmod.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT

ko_path=
if [[ -n $prebuilt ]]; then
    [[ -f $prebuilt && -s $prebuilt ]] || die "Missing prebuilt module: $prebuilt"
    if command -v modinfo >/dev/null 2>&1; then
        vm=$(modinfo -F vermagic -- "$prebuilt" 2>/dev/null || true)
        if [[ -n $vm && $vm != "$krel "* ]]; then
            die "Prebuilt module vermagic ($vm) does not match kernel $krel"
        fi
    fi
    ko_path=$prebuilt
else
    if [[ -z $kdir ]]; then kdir=/lib/modules/$krel/build; fi
    if [[ ! -d $kdir ]]; then
        printf 'DualFusion: Kernel headers not found at %s\n' "$kdir" >&2
        if [[ -r /etc/os-release ]] && grep -qi '^ID=steamos' /etc/os-release; then
            cat >&2 <<EOF
On SteamOS you do NOT need to disable read-only rootfs to load the module:
  1. Extract the matching linux-neptune-*-headers package for $krel into a temp dir, then run:
       $0 --kdir /tmp/neptune-headers/usr/lib/modules/$krel/build
  2. Or install a matching prebuilt module with:
       $0 --prebuilt /path/to/dualfusion_usb_oc.ko
EOF
        else
            printf 'Install kernel headers for %s (e.g. linux-headers) and re-run: %s\n' "$krel" "$0" >&2
        fi
        exit 1
    fi
    for name in "${kmod_files[@]}"; do
        [[ -s $kmod_src/$name ]] || die "Missing kmod source: $kmod_src/$name"
        install -m644 -- "$kmod_src/$name" "$work/$name"
    done
    command -v make >/dev/null 2>&1 || die 'Missing make; install build tools to compile dualfusion_usb_oc.ko'
    make_args=(-C "$kdir" "M=$work")
    if grep -qx 'CONFIG_CC_IS_CLANG=y' "$kdir/.config" 2>/dev/null; then
        command -v clang >/dev/null 2>&1 || die 'Kernel requires clang (CONFIG_CC_IS_CLANG=y)'
        make_args+=(LLVM=1)
    else
        command -v gcc >/dev/null 2>&1 || die 'Missing gcc; install gcc to compile dualfusion_usb_oc.ko'
    fi
    if (( dry_run )); then
        preview make "${make_args[@]}" modules
        ko_path=$work/dualfusion_usb_oc.ko
    else
        printf 'Building dualfusion_usb_oc.ko for kernel %s...\n' "$krel"
        make "${make_args[@]}" modules
        ko_path=$work/dualfusion_usb_oc.ko
        [[ -s $ko_path ]] || die 'Kernel module build did not produce dualfusion_usb_oc.ko'
    fi
fi

udev_step install -D -o root -g root -m 0644 -- "$ko_path" "$target"
if [[ -f $system_dir/$oc_service ]]; then
    udev_step systemctl daemon-reload
    udev_step systemctl enable "$oc_service"
fi
if [[ $krel == "$(uname -r)" ]]; then
    if [[ -d /sys/module/dualfusion_usb_oc ]]; then
        udev_step rmmod dualfusion_usb_oc || :
    fi
    udev_step insmod "$target" "overclock=$oc_default"
fi
printf 'Installed and loaded DualFusion 1000 Hz module at %s (overclock=%s)\n' "$target" "$oc_default"
