//! Linux UAPI boundary; all device descriptors are owned by RAII wrappers.
pub mod hidhide;
pub mod hidraw;
pub mod rt;
pub mod uhid_out;
pub mod uinput_out;

use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

fn open(path: impl AsRef<Path>) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(path)
}
fn checked(rc: libc::c_int) -> io::Result<usize> {
    if rc < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(rc as usize)
    }
}
fn report(file: &mut File, data: &[u8]) -> io::Result<()> {
    // HID is message-oriented: never retry a short write as a second report.
    if file.write(data)? == data.len() {
        Ok(())
    } else {
        Err(io::ErrorKind::WriteZero.into())
    }
}
