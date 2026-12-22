//! Linux-native isolation. Never change ownership, group, mode, or the ACL of
//! another user. Losing the daemon closes all grabs and the ACL lease pipe.
use super::{checked, hidraw::Device};
use std::{
    fs::{self, File},
    io::{self, Write},
    os::{fd::AsRawFd, unix::process::CommandExt},
    process::{Child, Command, Stdio},
};

pub trait HidrawAclController {
    fn isolate(&mut self, device: &Device) -> io::Result<()>;
    fn restore(&mut self) -> io::Result<()>;
}

pub struct NoopAclController;
impl HidrawAclController for NoopAclController {
    fn isolate(&mut self, _: &Device) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
    fn restore(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Default)]
pub struct SetfaclController {
    lease: Option<Child>,
}

fn user_entry(text: &str, uid: u32) -> Option<&str> {
    let prefix = format!("user:{uid}:");
    text.lines().find(|line| line.starts_with(&prefix))
}

impl SetfaclController {
    fn lease(&mut self, file: &File, uid: u32) -> io::Result<()> {
        self.restore()?;
        let acl = Command::new("getfacl")
            .args(["-cpnE", "--", "/proc/self/fd/0"])
            .stdin(Stdio::from(file.try_clone()?))
            .output()?;
        if !acl.status.success() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let text = std::str::from_utf8(&acl.stdout).map_err(|_| io::ErrorKind::InvalidData)?;
        let original = user_entry(text, uid).ok_or(io::ErrorKind::PermissionDenied)?;
        // The helper blocks reading the last ACL entry until EOF. Even on
        // SIGKILL the kernel closes our writing end. Its stdout is a duplicate
        // of the open hidraw descriptor, pinning the inode across hot-unplug.
        let mut restore = Command::new("setfacl");
        restore
            .args(["-n", "-M", "-", "--", "/proc/self/fd/1"])
            .stdout(Stdio::from(file.try_clone()?))
            .stdin(Stdio::piped())
            .process_group(0);
        // SAFETY: only async-signal-safe operations between fork and exec.
        // A service-group SIGTERM must not kill the restorer before pipe EOF.
        unsafe {
            restore.pre_exec(|| {
                let mut blocked: libc::sigset_t = std::mem::zeroed();
                libc::sigemptyset(&mut blocked);
                libc::sigaddset(&mut blocked, libc::SIGTERM);
                libc::sigaddset(&mut blocked, libc::SIGINT);
                if libc::sigprocmask(libc::SIG_BLOCK, &blocked, std::ptr::null_mut()) != 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let mut helper = restore.spawn()?;
        if let Err(e) = helper
            .stdin
            .as_mut()
            .unwrap()
            .write_all(original.as_bytes())
        {
            drop(helper.stdin.take());
            let _ = helper.wait();
            return Err(e);
        }
        self.lease = Some(helper);
        let changed = Command::new("setfacl")
            .args(["-n", "-m", &format!("u:{uid}:---"), "--", "/proc/self/fd/1"])
            .stdout(Stdio::from(file.try_clone()?))
            .status()?;
        // Verify the effective named grant instead of trusting setfacl's exit.
        let verify = Command::new("getfacl")
            .args(["-cpnE", "--", "/proc/self/fd/0"])
            .stdin(Stdio::from(file.try_clone()?))
            .output();
        if !changed.success()
            || !verify.is_ok_and(|out| {
                out.status.success()
                    && user_entry(&String::from_utf8_lossy(&out.stdout), uid)
                        .is_some_and(|v| v.ends_with(":---"))
            })
        {
            self.restore()?;
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }
}
impl HidrawAclController for SetfaclController {
    fn isolate(&mut self, device: &Device) -> io::Result<()> {
        // SAFETY: geteuid has no preconditions.
        self.lease(&device.file, unsafe { libc::geteuid() })
    }
    fn restore(&mut self) -> io::Result<()> {
        if let Some(mut helper) = self.lease.take() {
            drop(helper.stdin.take());
            if !helper.wait()?.success() {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
        }
        Ok(())
    }
}
impl Drop for SetfaclController {
    fn drop(&mut self) {
        if let Err(e) = self.restore() {
            eprintln!("ACL restore: {e}");
        }
    }
}

pub struct Isolation {
    grabs: Vec<File>,
    acl: Box<dyn HidrawAclController>,
    pub degraded: bool,
    access_path: std::ffi::CString,
    next_check: u64,
}

fn grab(file: &File, enabled: bool) -> io::Result<()> {
    // SAFETY: EVIOCGRAB takes a scalar boolean, not a pointer.
    checked(unsafe {
        libc::ioctl(
            file.as_raw_fd(),
            libc::_IOW::<i32>('E' as u32, 0x90),
            i32::from(enabled),
        )
    })?;
    Ok(())
}
impl Isolation {
    // Recheck against the pinned inode rather than a reusable hidraw name.
    // An ACL lease cannot invalidate descriptors that are already open.
    pub fn check(&mut self, now: u64) -> bool {
        if !self.degraded && now >= self.next_check {
            self.next_check = now.saturating_add(1_000_000);
            self.degraded = [libc::R_OK, libc::W_OK].into_iter().any(|mode| {
                // SAFETY: access_path is a live NUL-terminated /proc/self/fd/N.
                (unsafe { libc::access(self.access_path.as_ptr(), mode) == 0 })
                    || io::Error::last_os_error().raw_os_error() != Some(libc::EACCES)
            });
        }
        self.degraded
    }

    pub fn acquire(device: &Device, acl: Box<dyn HidrawAclController>) -> Self {
        let mut guard = Self {
            grabs: Vec::new(),
            acl,
            degraded: false,
            access_path: std::ffi::CString::new(format!(
                "/proc/self/fd/{}",
                device.file.as_raw_fd()
            ))
            .unwrap(),
            next_check: 0,
        };
        if let Ok(nodes) = fs::read_dir("/sys/class/input") {
            for entry in nodes.flatten() {
                let name = entry.file_name();
                if !name.as_encoded_bytes().starts_with(b"event")
                    || !entry
                        .path()
                        .canonicalize()
                        .is_ok_and(|p| p.starts_with(&device.parent))
                {
                    continue;
                }
                match File::open(std::path::Path::new("/dev/input").join(name)).and_then(|f| {
                    grab(&f, true)?;
                    Ok(f)
                }) {
                    Ok(file) => guard.grabs.push(file),
                    Err(e) => {
                        guard.degraded = true;
                        eprintln!("EVIOCGRAB: {e}");
                    }
                }
            }
        }
        if guard.grabs.is_empty() {
            guard.degraded = true;
        }
        if let Err(e) = guard.acl.isolate(device) {
            guard.degraded = true;
            eprintln!("hidraw ACL unavailable; keeping evdev grabs: {e}");
        }
        guard
    }
}
impl Drop for Isolation {
    fn drop(&mut self) {
        if let Err(e) = self.acl.restore() {
            eprintln!("ACL restore: {e}");
        }
        for file in &self.grabs {
            let _ = grab(file, false);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    // Optional real ACL exercise, never against a device or a pre-existing file.
    #[test]
    fn restore_on_writer_loss_with_a_disposable_file() {
        if std::env::var_os("DUALFUSION_TEST_ACL").is_none() {
            return;
        }
        let path = std::env::temp_dir().join(format!("dualfusion-acl-{}", std::process::id()));
        let file = File::create_new(&path).unwrap();
        // SAFETY: geteuid takes no arguments.
        let uid = unsafe { libc::geteuid() };
        assert!(
            Command::new("setfacl")
                .args(["-m", &format!("u:{uid}:rw-")])
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        let entry = || {
            let output = Command::new("getfacl")
                .args(["-cpnE"])
                .arg(&path)
                .output()
                .unwrap();
            user_entry(std::str::from_utf8(&output.stdout).unwrap(), uid)
                .unwrap()
                .to_string()
        };
        let before = entry();
        let mut acl = SetfaclController::default();
        acl.lease(&file, uid).unwrap();
        assert_eq!(entry(), format!("user:{uid}:---"));
        // Model daemon death: lose only the pipe, without running restore().
        let mut helper = acl.lease.take().unwrap();
        drop(helper.stdin.take());
        assert!(helper.wait().unwrap().success());
        assert_eq!(entry(), before);
        acl.lease(&file, uid).unwrap();
        drop(acl);
        assert_eq!(entry(), before);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn only_restrict_an_existing_exact_named_user_grant() {
        let acl = "user::rw-\nuser:10001:r--\nuser:1000:rw-\nmask::rw-\n";
        assert_eq!(user_entry(acl, 1000), Some("user:1000:rw-"));
        assert_eq!(user_entry(acl, 100), None);
    }
}
