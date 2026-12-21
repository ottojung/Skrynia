use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

pub(super) fn open(path: &Path, create: bool) -> io::Result<File> {
    // Creation mode follows ordinary POSIX semantics (umask-filtered);
    // the kernel applies no discretionary permission hardening.
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(create)
        .mode(0o666)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    if !file.metadata()?.is_file()
        || unsafe { libc::fstatfs(file.as_raw_fd(), &mut stat) } != 0
        || stat.f_type != libc::TMPFS_MAGIC
    {
        return Err(io::Error::other("RAM backing must be a regular tmpfs file"));
    }
    Ok(file)
}

// The directory owner is exclusive. Wait for calls already using the
// retired inode before publishing its replacement. Later stale calls
// fail the owner check, so no old provider call can cross the restart.
pub(super) fn drain_previous(dir: &Path) -> io::Result<Option<File>> {
    let file = match open(&dir.join("ram"), false) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    loop {
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == 0 {
            return Ok(Some(file));
        }
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
}
