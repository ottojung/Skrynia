use super::Ram;
mod file;
mod lock;
mod mapping;
mod named;
mod owner;
pub(super) use lock::access;
pub(super) use mapping::Mapping;

use std::fs::File;
use std::os::fd::FromRawFd;

impl Ram {
    pub fn anonymous() -> std::io::Result<Self> {
        let fd = unsafe { libc::memfd_create(c"skrynia-ram".as_ptr(), libc::MFD_CLOEXEC) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let file = unsafe { File::from_raw_fd(fd) };
        owner::claim(&file)?;
        Ok(Self {
            file,
            _directory: None,
            attached: false,
        })
    }
}
