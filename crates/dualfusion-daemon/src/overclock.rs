//! Read-only inspection. A descriptor interval is not a measurement, and an
//! usbhid boot argument alone does not prove the active driver honored it.
use dualfusion_ipc::PollingStats;
use serde_json::{Value, json};
use std::{fs, path::Path};

#[derive(Default, Debug, Clone, Copy)]
pub struct UsbInfo {
    interval: Option<u8>,
    high_speed: Option<bool>,
    boot: Option<u32>,
    module: Option<u32>,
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
        let mut info = Self {
            boot: fs::read_to_string("/proc/cmdline")
                .ok()
                .and_then(|s| boot_override(&s)),
            module: fs::read_to_string("/sys/module/usbhid/parameters/jspoll")
                .ok()
                .and_then(|s| s.trim().parse().ok()),
            ..Self::default()
        };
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
pub fn report(info: UsbInfo, usb: bool, simulated: bool, stats: &PollingStats) -> Value {
    json!({"wired":usb,"simulated":simulated,"bInterval":info.interval,"descriptor_interval_us":info.nominal(),
        "usbhid.jspoll":info.boot,"module_jspoll":info.module,"measured":stats,
        "guidance":if simulated {"Synthetic reports; not evidence of physical USB speed."}else{guidance(usb,stats)}})
}

#[cfg(test)]
mod tests {
    use super::*;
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
            ..Default::default()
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
