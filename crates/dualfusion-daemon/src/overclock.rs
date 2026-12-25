//! Runtime USB polling and inspection. A descriptor interval is not a measurement, and an
//! usbhid boot argument alone does not prove the active driver honored it.
use crate::linux::hidhide::{poll_socket, socket_available};
use dualfusion_ipc::PollingStats;
use rustix::fs::{Access, access};
use serde_json::{Value, json};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

const OC_PARAM: &str = "/sys/module/dualfusion_usb_oc/parameters/overclock";
const JSPOLL: &str = "/sys/module/usbhid/parameters/jspoll";

// No caller-provided shell text, paths, interface names or external utilities.
// The usbhid driver's symlinks refer to interfaces; their physical parent is
// the USB device (not an audio sibling, hidraw node or virtual controller).
const APPLY: &str = r#"
set -eu
case "$1" in 0|1) ;; *) exit 2 ;; esac
driver=/sys/bus/usb/drivers/usbhid
oc=/sys/module/dualfusion_usb_oc/parameters/overclock
jspoll=/sys/module/usbhid/parameters/jspoll
if [ -f "$oc" ]; then
    printf '%s' "$1" > "$oc"
    if [ -f "$jspoll" ]; then printf '%s' "$1" > "$jspoll"; fi
else
    printf '%s' "$1" > "$jspoll"
fi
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

fn executable(name: &str) -> Option<PathBuf> {
    std::iter::once(PathBuf::from("/run/wrappers/bin"))
        .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default()))
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|p| p.is_file() && access(p, Access::EXEC_OK).is_ok())
}

fn command(enabled: bool) -> Option<Command> {
    let value = if enabled { "1" } else { "0" };
    if !has_parameter() {
        return None;
    }
    let mut cmd = if [OC_PARAM, JSPOLL]
        .into_iter()
        .filter(|p| Path::new(p).is_file())
        .chain([
            "/sys/bus/usb/drivers/usbhid/unbind",
            "/sys/bus/usb/drivers/usbhid/bind",
        ])
        .all(|p| access(p, Access::WRITE_OK).is_ok())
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

fn has_parameter() -> bool {
    Path::new(OC_PARAM).is_file() || Path::new(JSPOLL).is_file()
}

fn active_from(oc: &Path, jspoll: &Path) -> Option<u32> {
    match fs::read_to_string(oc).as_deref().map(str::trim) {
        Ok("Y" | "1") => Some(1),
        Ok("N" | "0") => Some(0),
        _ => fs::read_to_string(jspoll).ok()?.trim().parse().ok(),
    }
}

fn active() -> Option<u32> {
    active_from(Path::new(OC_PARAM), Path::new(JSPOLL))
}

pub fn set_jspoll(enabled: bool) -> io::Result<()> {
    let ok = if socket_available() {
        poll_socket(enabled)?;
        true
    } else {
        command(enabled)
            .ok_or_else(|| io::Error::other("USB polling control unavailable"))?
            .status()?
            .success()
    };
    if !ok || active() != Some(u32::from(enabled)) {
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
        "Below 1 kHz: xHCI can stay at 250 Hz despite usbhid.jspoll=1. For standard DualSense, check that dualfusion_usb_oc is loaded and overclock is enabled, then remeasure. Check the cable and HID interrupt interval."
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
            (has_parameter() && socket_available()) || command(true).is_some(),
        )
    };
    json!({"wired":usb,"simulated":simulated,"bInterval":info.interval,"descriptor_interval_us":info.nominal(),
        "usbhid.jspoll":boot,"module_jspoll":module,"measured":stats,
        "requested_boot_jspoll":boot,"active_module_jspoll":module,"can_toggle":can_toggle,
        "oc_module_loaded":!simulated && Path::new(OC_PARAM).is_file(),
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
        // Replace all absolute sysfs literals, then run without any privilege
        // mechanism. Invalid input must fail before opening the parameter.
        let script = APPLY
            .replace(OC_PARAM, "./overclock")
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
        let jspoll = root.join("jspoll");
        let oc = root.join("overclock");
        assert!(!jspoll.exists());
        fs::write(&oc, "N\n").unwrap();
        assert!(run("1"));
        assert_eq!(active_from(&oc, &jspoll), Some(1));
        assert!(!jspoll.exists());
        fs::write(&jspoll, "4\n").unwrap();
        for (value, expected) in [("N", 0), ("0", 0), ("Y", 1), ("1", 1)] {
            fs::write(&oc, format!("{value}\n")).unwrap();
            assert_eq!(active_from(&oc, &jspoll), Some(expected));
        }
        assert!(run("0"));
        assert_eq!(fs::read_to_string(&oc).unwrap(), "0");
        assert_eq!(fs::read_to_string(&jspoll).unwrap(), "0");
        fs::remove_file(&oc).unwrap();
        assert_eq!(active_from(&oc, &jspoll), Some(0));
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
