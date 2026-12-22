use super::{checked, open, report};
use crate::{audio::Audio, bt_pacer::BtThread};
use dualfusion_proto::{self as proto, ControllerModel, OutputState47, RawFrame, Transport};
use std::sync::Arc;
use std::{
    fs::{self, File},
    io::{self, Read},
    os::fd::AsRawFd,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity {
    pub model: ControllerModel,
    pub transport: Transport,
}
fn identify(bus: u32, vid: u16, pid: u16) -> Option<Identity> {
    if vid != proto::SONY_VID {
        return None;
    }
    let model = match pid {
        proto::DUALSENSE_PID => ControllerModel::DualSense,
        proto::DUALSENSE_EDGE_PID => ControllerModel::DualSenseEdge,
        _ => return None,
    };
    let transport = match bus {
        3 => Transport::Usb,
        5 => Transport::Bluetooth,
        _ => return None,
    };
    Some(Identity { model, transport })
}

fn sysfs_identity(uevent: &str) -> Option<Identity> {
    if uevent
        .lines()
        .any(|line| line.starts_with("HID_PHYS=dualfusion/"))
    {
        return None;
    }
    let mut fields = uevent
        .lines()
        .find_map(|line| line.strip_prefix("HID_ID="))?
        .split(':');
    let mut next = || u32::from_str_radix(fields.next()?, 16).ok();
    identify(next()?, next()?.try_into().ok()?, next()?.try_into().ok()?)
}

#[repr(C)]
#[derive(Default)]
struct RawInfo {
    bus: u32,
    vendor: u16,
    product: u16,
}

pub struct Device {
    pub file: File,
    pub parent: PathBuf,
    pub id: Identity,
    bt: Option<BtThread>,
    pub calibration: Option<[u8; 41]>,
}

pub fn candidates() -> io::Result<Vec<PathBuf>> {
    let mut devices = Vec::new();
    for item in fs::read_dir("/sys/class/hidraw")?.flatten() {
        let path = item.path();
        if let Ok(text) = fs::read_to_string(path.join("device/uevent"))
            && let Some(id) = sysfs_identity(&text)
        {
            devices.push((id.transport != Transport::Usb, path));
        }
    }
    devices.sort();
    Ok(devices.into_iter().map(|(_, path)| path).collect())
}

impl Device {
    #[cfg(test)]
    pub fn simulated_usb(file: File) -> Self {
        Self {
            file,
            id: Identity {
                model: ControllerModel::DualSense,
                transport: Transport::Usb,
            },
            parent: PathBuf::new(),
            bt: None,
            calibration: None,
        }
    }

    pub fn connect(sys: &Path, audio: &Arc<Audio>) -> io::Result<Self> {
        Self::open_candidate(sys, audio, false)
    }

    pub fn probe_usb(audio: &Arc<Audio>) -> Option<Self> {
        candidates()
            .ok()?
            .iter()
            .find_map(|sys| Self::open_candidate(sys, audio, true).ok())
    }

    fn open_candidate(sys: &Path, audio: &Arc<Audio>, usb_only: bool) -> io::Result<Self> {
        let parent = sys.join("device").canonicalize()?;
        let expected = sysfs_identity(&fs::read_to_string(parent.join("uevent"))?)
            .ok_or(io::ErrorKind::InvalidInput)?;
        if usb_only && expected.transport != Transport::Usb {
            return Err(io::ErrorKind::NotFound.into());
        }
        let path = Path::new("/dev").join(sys.file_name().ok_or(io::ErrorKind::InvalidInput)?);
        let file = open(&path)?;
        Self::from_file(file, parent, expected, audio)
    }

    pub fn replace_rebound(&mut self, file: File, audio: &Arc<Audio>) -> io::Result<()> {
        use std::os::unix::fs::MetadataExt;
        let dev = file.metadata()?.rdev();
        let parent = PathBuf::from(format!(
            "/sys/dev/char/{}:{}/device",
            libc::major(dev),
            libc::minor(dev)
        ))
        .canonicalize()?;
        if parent != self.parent {
            return Err(io::ErrorKind::InvalidData.into());
        }
        *self = Self::from_file(file, parent, self.id, audio)?;
        Ok(())
    }

    pub fn stop_bt(&mut self) {
        self.bt = None;
    }

    pub fn start_bt(&mut self, audio: &Arc<Audio>) -> io::Result<()> {
        if self.id.transport == Transport::Bluetooth {
            self.bt = Some(BtThread::start(self.file.try_clone()?, audio.clone())?);
        }
        Ok(())
    }

    fn from_file(
        file: File,
        parent: PathBuf,
        expected: Identity,
        audio: &Arc<Audio>,
    ) -> io::Result<Self> {
        let mut info = RawInfo::default();
        // SAFETY: HIDIOCGRAWINFO writes exactly struct hidraw_devinfo.
        checked(unsafe {
            libc::ioctl(
                file.as_raw_fd(),
                libc::_IOR::<RawInfo>('H' as u32, 3),
                &mut info,
            )
        })?;
        if identify(info.bus, info.vendor, info.product) != Some(expected) {
            return Err(io::ErrorKind::NotFound.into());
        }
        let mut dev = Self {
            file,
            parent,
            id: expected,
            bt: None,
            calibration: None,
        };
        // Reading calibration switches Bluetooth from basic to enhanced reports.
        match dev.feature::<41>(5) {
            Ok(data) => dev.calibration = Some(data),
            Err(e) if expected.transport == Transport::Bluetooth => {
                eprintln!("BT feature 05 unavailable, accepting basic reports: {e}")
            }
            Err(_) => {}
        }
        dev.start_bt(audio)?;
        Ok(dev)
    }
    pub fn feature<const N: usize>(&self, id: u8) -> io::Result<[u8; N]> {
        let mut data = [0; N];
        data[0] = id;
        // SAFETY: HIDIOCGFEATURE takes an in/out array of the encoded byte length.
        let n = checked(unsafe {
            libc::ioctl(
                self.file.as_raw_fd(),
                libc::_IOWR::<[u8; N]>('H' as u32, 7),
                data.as_mut_ptr(),
            )
        })?;
        if n != N || data[0] != id {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(data)
    }
    pub fn descriptor(&self) -> Option<Vec<u8>> {
        if self.id.transport != Transport::Usb {
            return None;
        }
        fs::read(self.parent.join("report_descriptor"))
            .ok()
            .filter(|d| !d.is_empty() && d.len() <= 4096)
    }
    pub fn read(&mut self) -> io::Result<Option<RawFrame>> {
        let mut bytes = [0; 512];
        let n = match self.file.read(&mut bytes) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => n,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                return Ok(None);
            }
            Err(e) => return Err(e),
        };
        let report = &bytes[..n];
        if let Some(bt) = &self.bt {
            let duplex = bt.duplex();
            if duplex && bt.mic(report) {
                return Ok(None);
            }
            return Ok(proto::parse_bt_gamepad(report, duplex).ok());
        }
        Ok(proto::parse_usb_input(report).ok())
    }
    pub fn write(&mut self, body: &OutputState47) -> io::Result<()> {
        match self.id.transport {
            Transport::Usb => {
                let mut data = [0; 48];
                proto::write_usb_output_02(body, &mut data);
                report(&mut self.file, &data)
            }
            Transport::Bluetooth => {
                self.bt
                    .as_ref()
                    .ok_or(io::ErrorKind::NotConnected)?
                    .state(*body);
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter_usb_bt_and_virtual_devices() {
        assert_eq!(
            sysfs_identity("HID_ID=0003:0000054C:00000CE6\n")
                .unwrap()
                .transport,
            Transport::Usb
        );
        let id = sysfs_identity("HID_ID=0005:0000054c:00000df2").unwrap();
        assert_eq!(
            (id.transport, id.model),
            (Transport::Bluetooth, ControllerModel::DualSenseEdge)
        );
        for bad in [
            "HID_ID=0003:054C:0CE6\nHID_PHYS=dualfusion/usb",
            "HID_ID=0003:054c:09cc",
            "HID_ID=0003:0000:0ce6",
            "HID_ID=0001:054c:0ce6",
            "HID_ID=broken",
        ] {
            assert!(sysfs_identity(bad).is_none());
        }
    }
}
