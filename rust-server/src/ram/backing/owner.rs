use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;

// OFD record locks are independent of the flock used to coordinate resize.
// The original owner file description holds an exclusive liveness marker.
fn marker(kind: libc::c_short) -> libc::flock {
    libc::flock {
        l_type: kind,
        l_whence: libc::SEEK_SET as _,
        l_start: 0,
        l_len: 1,
        l_pid: 0,
    }
}

pub(super) fn claim(file: &File) -> io::Result<()> {
    let lock = marker(libc::F_WRLCK as _);
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_OFD_SETLK, &lock) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub(super) fn check(file: &File) -> io::Result<()> {
    let mut lock = marker(libc::F_WRLCK as _);
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_OFD_GETLK, &mut lock) } < 0 {
        return Err(io::Error::last_os_error());
    }
    if lock.l_type == libc::F_UNLCK as libc::c_short {
        return Err(io::Error::new(
            io::ErrorKind::NotConnected,
            "RAM owner is gone",
        ));
    }
    Ok(())
}
