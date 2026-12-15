use super::Ram;
use super::owner;
use std::fs::{File, OpenOptions};
use std::os::fd::AsRawFd;

// Reopen rather than dup: flock locks belong to open file descriptions.
// Shared access locks coexist; resize has exclusive access. Closing the
// independent description releases its lock even on unwinding.
pub(crate) fn access(ram: &Ram, exclusive: bool) -> Result<File, &'static str> {
    let path = format!("/proc/self/fd/{}", ram.file.as_raw_fd());
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|_| "io")?;
    let op = if exclusive {
        libc::LOCK_EX
    } else {
        libc::LOCK_SH
    };
    loop {
        if unsafe { libc::flock(file.as_raw_fd(), op) } == 0 {
            break;
        }
        if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return Err("io");
        }
    }
    if ram.attached {
        owner::check(&file).map_err(|_| "io")?;
    }
    Ok(file)
}
