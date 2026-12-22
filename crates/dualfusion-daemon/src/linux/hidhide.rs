//! Isolation leases live exactly as long as the associated evdev grabs.
use super::{checked, hidraw::Device};
use crate::audio::Audio;
use rustix::{
    fs::{Access, access},
    net::{
        RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, SendAncillaryBuffer,
        SendAncillaryMessage, SendFlags, recvmsg, sendmsg,
    },
};
use std::{
    fs::{self, File},
    io::{self, IoSlice, IoSliceMut, Read, Write},
    mem::MaybeUninit,
    os::{
        fd::{AsFd, AsRawFd, OwnedFd},
        unix::{
            fs::{FileTypeExt, MetadataExt},
            net::UnixStream,
            process::CommandExt,
        },
    },
    path::Path,
    process::{Child, Command, Stdio},
    sync::Arc,
};

const WRAPPER: &str = "/run/wrappers/bin/dualfusion-acl-helper";
const SOCKET: &str = "/run/dualfusion/priv.sock";

fn wrapper_available() -> bool {
    Path::new(WRAPPER).is_file() && access(WRAPPER, Access::EXEC_OK).is_ok()
}

pub fn socket_available() -> bool {
    fs::metadata(SOCKET).is_ok_and(|m| m.file_type().is_socket())
        && access(SOCKET, Access::WRITE_OK).is_ok()
}

pub fn helper_available() -> bool {
    wrapper_available() || socket_available()
}

pub fn has_external_holders(file: &File) -> bool {
    let Ok(target) = file.metadata() else {
        return false;
    };
    let Ok(processes) = fs::read_dir("/proc") else {
        return false;
    };
    processes.flatten().any(|process| {
        let Ok(pid) = process.file_name().to_string_lossy().parse::<u32>() else {
            return false;
        };
        pid != std::process::id()
            && fs::read_dir(process.path().join("fd")).is_ok_and(|fds| {
                fds.flatten().any(|fd| {
                    fs::metadata(fd.path())
                        .is_ok_and(|m| m.file_type().is_char_device() && m.rdev() == target.rdev())
                })
            })
    })
}

fn spawn_guard(cmd: &mut Command) -> io::Result<Child> {
    // A service-group SIGTERM must not kill the restorer before lease EOF.
    // SAFETY: only async-signal-safe operations between fork and exec.
    unsafe {
        cmd.process_group(0).pre_exec(|| {
            let mut blocked: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut blocked);
            libc::sigaddset(&mut blocked, libc::SIGTERM);
            libc::sigaddset(&mut blocked, libc::SIGINT);
            checked(libc::sigprocmask(
                libc::SIG_BLOCK,
                &blocked,
                std::ptr::null_mut(),
            ))?;
            Ok(())
        });
    }
    cmd.spawn()
}

fn send_fd(mut stream: &UnixStream, command: &[u8], file: &File) -> io::Result<()> {
    let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
    let files = [file.as_fd()];
    let mut control = SendAncillaryBuffer::new(&mut space);
    assert!(control.push(SendAncillaryMessage::ScmRights(&files)));
    let n = sendmsg(
        stream,
        &[IoSlice::new(command)],
        &mut control,
        SendFlags::NOSIGNAL,
    )?;
    stream.write_all(&command[n..])
}

fn response(mut stream: &UnixStream) -> io::Result<Option<File>> {
    let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
    let mut control = RecvAncillaryBuffer::new(&mut space);
    stream.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;
    let mut status = [0; 3];
    let msg = recvmsg(
        stream,
        &mut [IoSliceMut::new(&mut status)],
        &mut control,
        RecvFlags::CMSG_CLOEXEC,
    )?;
    stream.read_exact(&mut status[msg.bytes..])?;
    if &status != b"OK\n" {
        return Err(io::Error::other("privileged helper rejected request"));
    }
    Ok(control.drain().find_map(|c| match c {
        RecvAncillaryMessage::ScmRights(mut fds) => fds.next().map(File::from),
        _ => None,
    }))
}

pub fn poll_socket(enabled: bool) -> io::Result<()> {
    let mut stream = UnixStream::connect(SOCKET)?;
    stream.write_all(if enabled { b"poll 1\n" } else { b"poll 0\n" })?;
    response(&stream)?;
    Ok(())
}

struct PrivHelperController {
    stream: UnixStream,
    child: Option<Child>,
}

impl PrivHelperController {
    fn connect() -> io::Result<Self> {
        let (stream, child) = if wrapper_available() {
            let (client, server) = UnixStream::pair()?;
            let child = spawn_guard(
                Command::new(WRAPPER)
                    .arg("--socket")
                    .stdin(OwnedFd::from(server)),
            )?;
            (client, Some(child))
        } else {
            (UnixStream::connect(SOCKET)?, None)
        };
        Ok(Self { stream, child })
    }

    fn isolate(file: &File) -> io::Result<Self> {
        let lease = Self::connect()?;
        send_fd(&lease.stream, b"isolate\n", file)?;
        response(&lease.stream)?;
        Ok(lease)
    }

    fn rebind_isolate(file: &File) -> io::Result<(File, Self)> {
        let lease = Self::connect()?;
        send_fd(&lease.stream, b"rebind_isolate\n", file)?;
        let new = response(&lease.stream)?.ok_or(io::ErrorKind::InvalidData)?;
        Ok((new, lease))
    }
}
impl Drop for PrivHelperController {
    fn drop(&mut self) {
        // Wait for restoration before a subsequent lease can see the old deny.
        let _ = self.stream.shutdown(std::net::Shutdown::Write);
        if let Some(child) = &mut self.child {
            if !child.wait().is_ok_and(|s| s.success()) {
                eprintln!("ACL helper failed");
            }
        } else {
            let _ = self.stream.read(&mut [0]);
        }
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
            .stdin(Stdio::piped());
        let mut helper = spawn_guard(&mut restore)?;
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
    helper: Option<PrivHelperController>,
    legacy: SetfaclController,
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

    pub fn acquire(device: &mut Device, audio: &Arc<Audio>, no_acl: bool, held: bool) -> Self {
        let privileged = !no_acl && helper_available();
        let mut helper = None;
        if held && privileged {
            device.stop_bt();
            match PrivHelperController::rebind_isolate(&device.file) {
                Ok((file, lease)) => {
                    if let Err(e) = device.replace_rebound(file, audio) {
                        eprintln!("rebound device unavailable: {e}");
                    } else {
                        helper = Some(lease);
                    }
                }
                Err(e) => {
                    eprintln!("HID rebind unavailable: {e}");
                    if let Err(e) = device.start_bt(audio) {
                        eprintln!("BT restart: {e}");
                    }
                }
            }
        }
        let mut guard = Self {
            grabs: Vec::new(),
            degraded: no_acl || (held && helper.is_none()),
            helper,
            legacy: SetfaclController::default(),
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
        let result = if no_acl || guard.helper.is_some() {
            Ok(())
        } else if privileged {
            PrivHelperController::isolate(&device.file).map(|lease| guard.helper = Some(lease))
        } else {
            // SAFETY: geteuid takes no arguments.
            guard.legacy.lease(&device.file, unsafe { libc::geteuid() })
        };
        if let Err(e) = result {
            guard.degraded = true;
            eprintln!("hidraw ACL unavailable; keeping evdev grabs: {e}");
        }
        guard
    }
}
impl Drop for Isolation {
    fn drop(&mut self) {
        self.helper = None;
        if let Err(e) = self.legacy.restore() {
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
    #[test]
    fn scm_rights_reply_keeps_the_received_file_alive() {
        let (a, b) = UnixStream::pair().unwrap();
        let file = File::open("/dev/null").unwrap();
        send_fd(&a, b"OK\n", &file).unwrap();
        drop(file);
        let fd = response(&b).unwrap().unwrap();
        assert_eq!(
            fd.metadata().unwrap().rdev(),
            fs::metadata("/dev/null").unwrap().rdev()
        );
        send_fd(&a, b"ERR\n", &fd).unwrap();
        assert!(response(&b).is_err());
    }

    #[test]
    fn external_holder_excludes_our_own_descriptor() {
        let mut master = -1;
        let mut slave = -1;
        // SAFETY: openpty initializes both descriptors; optional arguments are null.
        let (master, file) = unsafe {
            use std::{os::fd::FromRawFd, ptr::null_mut};
            assert_eq!(
                libc::openpty(&mut master, &mut slave, null_mut(), null_mut(), null_mut()),
                0
            );
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
        assert!(!has_external_holders(&file));
        let mut child = Command::new("cat")
            .stdin(file.try_clone().unwrap())
            .spawn()
            .unwrap();
        let held = has_external_holders(&file);
        child.kill().unwrap();
        child.wait().unwrap();
        drop(master);
        assert!(held);
        assert!(!has_external_holders(&file));
    }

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
