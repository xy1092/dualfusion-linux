//! Runtime USB polling and inspection. A descriptor interval is not a measurement, and an
//! usbhid boot argument alone does not prove the active driver honored it.
use dualfusion_ipc::PollingStats;
use serde_json::{Value, json};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

const JSPOLL: &str = "/sys/module/usbhid/parameters/jspoll";

// No caller-provided shell text, paths, interface names or external utilities.
// The usbhid driver's symlinks refer to interfaces; their physical parent is
// the USB device (not an audio sibling, hidraw node or virtual controller).
const APPLY: &str = r#"
set -eu
case "$1" in 0|1) ;; *) exit 2 ;; esac
driver=/sys/bus/usb/drivers/usbhid
printf '%s' "$1" > /sys/module/usbhid/parameters/jspoll
for iface in "$driver"/[0-9]*-*:*.*
do
    [ -L "$iface" ] || continue
    name=${iface##*/}
    case "$name" in *[!0-9.:-]*) continue ;; esac
    read -r class < "$iface/bInterfaceClass" || continue
    read -r vendor < "$iface/../idVendor" || continue
    read -r product < "$iface/../idProduct" || continue
    case "$class:$vendor:$product" in
        03:054c:0ce6|03:054c:0df2) ;;
        *) continue ;;
    esac
    printf '%s' "$name" > "$driver/unbind"
    printf '%s' "$name" > "$driver/bind"
done
"#;

fn accessible(path: &Path, mode: i32) -> bool {
    let Ok(name) = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()) else {
        return false;
    };
    // SAFETY: name is NUL-terminated and live for the call.
    unsafe { libc::access(name.as_ptr(), mode) == 0 }
}

fn executable(name: &str) -> Option<PathBuf> {
    std::iter::once(PathBuf::from("/run/wrappers/bin"))
        .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default()))
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|p| p.is_file() && accessible(p, libc::X_OK))
}

fn command(enabled: bool) -> Option<Command> {
    let value = if enabled { "1" } else { "0" };
    if !Path::new(JSPOLL).is_file() {
        return None;
    }
    let mut cmd = if [
        JSPOLL,
        "/sys/bus/usb/drivers/usbhid/unbind",
        "/sys/bus/usb/drivers/usbhid/bind",
    ]
    .iter()
    .all(|p| accessible(Path::new(p), libc::W_OK))
    {
        let mut sh = Command::new("/bin/sh");
        sh.env_clear();
        sh
    } else if let Some(helper) = executable("dualfusion-poll-helper") {
        let mut cmd = Command::new(helper);
        cmd.arg(value);
        return Some(cmd);
    } else {
        if fs::read_to_string("/proc/self/status").is_ok_and(|s| {
            s.lines().any(|l| {
                l.strip_prefix("NoNewPrivs:")
                    .is_some_and(|v| v.trim() == "1")
            })
        }) {
            return None;
        }
        let mut pk = Command::new(executable("pkexec")?);
        pk.args(["--disable-internal-agent", "/bin/sh"]);
        pk
    };
    cmd.args(["-c", APPLY, "dualfusion-poll", value]);
    Some(cmd)
}

fn active() -> Option<u32> {
    fs::read_to_string(JSPOLL).ok()?.trim().parse().ok()
}

pub fn set_jspoll(enabled: bool) -> io::Result<()> {
    let mut cmd =
        command(enabled).ok_or_else(|| io::Error::other("USB polling control unavailable"))?;
    if !cmd.status()?.success() || active() != Some(u32::from(enabled)) {
        return Err(io::Error::other(
            "USB polling permission, rebind or read-back failed; check poll_info",
        ));
    }
    Ok(())
}

#[derive(Default, Debug, Clone, Copy)]
pub struct UsbInfo {
    interval: Option<u8>,
    high_speed: Option<bool>,
}
fn boot_override(cmdline: &str) -> Option<u32> {
    cmdline
        .split_ascii_whitespace()
        .rev()
        .find_map(|v| v.strip_prefix("usbhid.jspoll=")?.parse().ok())
}

impl UsbInfo {
    pub fn inspect(hid: &Path) -> Self {
        // The HID parent's USB interface owns the interrupt IN endpoint.
        // Do not pick the unrelated isochronous USB Audio interfaces.
        let mut info = Self::default();
        for parent in hid.ancestors().take(4) {
            if let Ok(speed) = fs::read_to_string(parent.join("speed")) {
                info.high_speed = speed.trim().parse::<f32>().ok().map(|v| v >= 480.0);
                break;
            }
            let Ok(entries) = fs::read_dir(parent) else {
                continue;
            };
            for ep in entries.flatten() {
                if !ep.file_name().as_encoded_bytes().starts_with(b"ep_8") {
                    continue;
                }
                let kind = fs::read_to_string(ep.path().join("type")).unwrap_or_default();
                if !kind.trim().eq_ignore_ascii_case("interrupt") {
                    continue;
                }
                if let Ok(s) = fs::read_to_string(ep.path().join("bInterval")) {
                    info.interval = u8::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok();
                }
            }
        }
        info
    }
    fn nominal(&self) -> Option<u32> {
        let b = self.interval.filter(|&b| b != 0)?;
        match self.high_speed? {
            true if b <= 16 => Some(125 << (b - 1)),
            false => Some(u32::from(b) * 1000),
            _ => None,
        }
    }
}

pub fn guidance(usb: bool, stats: &PollingStats) -> &'static str {
    if !usb {
        "USB inspection requires a wired controller."
    } else if stats.hz == 0 {
        "Waiting for USB reports."
    } else if stats.hz >= 950 {
        "Measured rate is approximately 1 kHz or higher."
    } else {
        "Below 1 kHz: check the USB cable and HID interrupt endpoint. NixOS: consider boot.kernelParams = [ \"usbhid.jspoll=1\" ]; SteamOS: check supported boot options without modifying the rootfs. Reboot and remeasure; hid-playstation, firmware or the USB endpoint can limit the rate."
    }
}
pub fn report(info: UsbInfo, usb: bool, mock: Option<bool>, stats: &PollingStats) -> Value {
    let simulated = mock.is_some();
    let (boot, module, can_toggle) = if let Some(enabled) = mock {
        (None, Some(u32::from(enabled)), true)
    } else {
        (
            fs::read_to_string("/proc/cmdline")
                .ok()
                .and_then(|s| boot_override(&s)),
            active(),
            command(true).is_some(),
        )
    };
    json!({"wired":usb,"simulated":simulated,"bInterval":info.interval,"descriptor_interval_us":info.nominal(),
        "usbhid.jspoll":boot,"module_jspoll":module,"measured":stats,
        "requested_boot_jspoll":boot,"active_module_jspoll":module,"can_toggle":can_toggle,
        "measured_hz":usb.then_some(stats.hz),
        "guidance":if simulated {"Synthetic reports; not evidence of physical USB speed."}else{guidance(usb,stats)}})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn polling_script_only_rebinds_verified_sony_hid_interfaces() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!("df-poll-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let driver = root.join("driver");
        fs::create_dir(&driver).unwrap();
        // Replace both absolute sysfs literals, then run without any privilege
        // mechanism. Invalid input must fail before opening the parameter.
        let script = APPLY
            .replace(JSPOLL, "./jspoll")
            .replace("/sys/bus/usb/drivers/usbhid", "./driver");
        assert!(!script.contains("/sys/"));
        let run = |arg: &str| {
            Command::new("/bin/sh")
                .env_clear()
                .current_dir(&root)
                .args(["-c", &script, "test", arg])
                .status()
                .unwrap()
                .success()
        };
        assert!(!run("1; exit 0"));
        assert!(!root.join("jspoll").exists());
        for (i, (vid, pid, class)) in [
            ("054c", "09cc", "03"),
            ("0000", "0ce6", "03"),
            ("054c", "0df2", "01"),
            ("054c", "0ce6", "03"),
            ("054c", "0df2", "03"),
        ]
        .into_iter()
        .enumerate()
        {
            let device = root.join(format!("usb{i}"));
            let intf = device.join("interface");
            fs::create_dir_all(&intf).unwrap();
            fs::write(device.join("idVendor"), format!("{vid}\n")).unwrap();
            fs::write(device.join("idProduct"), format!("{pid}\n")).unwrap();
            fs::write(intf.join("bInterfaceClass"), format!("{class}\n")).unwrap();
            let name = format!("1-2.{i}:1.3");
            symlink(intf, driver.join(&name)).unwrap();
            let arg = if i % 2 == 0 { "0" } else { "1" };
            assert!(run(arg));
            assert_eq!(fs::read_to_string(root.join("jspoll")).unwrap(), arg);
            for file in ["bind", "unbind"] {
                let path = driver.join(file);
                if i < 3 {
                    assert!(!path.exists());
                } else {
                    assert_eq!(fs::read_to_string(path).unwrap(), name);
                }
            }
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn descriptor_speed_and_boot_override_are_independent() {
        assert_eq!(
            boot_override("quiet usbhid.jspoll=4 usb.jspoll=5 usbhid.jspoll=1"),
            Some(1)
        );
        assert_eq!(boot_override("Xusbhid.jspoll=9 usbhid.jspoll=bad"), None);
        let mut info = UsbInfo {
            interval: Some(4),
            high_speed: Some(false),
        };
        assert_eq!(info.nominal(), Some(4000));
        info.high_speed = Some(true);
        assert_eq!(info.nominal(), Some(1000));
        info.interval = Some(31);
        assert_eq!(info.nominal(), None);
    }
    #[test]
    fn fixture_selects_input_interrupt_not_audio() {
        let root = std::env::temp_dir().join(format!("df-ep-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("speed"), "12\n").unwrap();
        let intf = root.join("1-2:1.3");
        fs::create_dir_all(intf.join("hid")).unwrap();
        for (name, kind, period) in [
            ("ep_01", "Interrupt", "01"),
            ("ep_82", "Isochronous", "02"),
            ("ep_83", "Interrupt", "04"),
        ] {
            let ep = intf.join(name);
            fs::create_dir(&ep).unwrap();
            fs::write(ep.join("type"), kind).unwrap();
            fs::write(ep.join("bInterval"), period).unwrap();
        }
        let info = UsbInfo::inspect(&intf.join("hid"));
        assert_eq!(info.nominal(), Some(4000));
        fs::remove_dir_all(root).unwrap();
    }
}
