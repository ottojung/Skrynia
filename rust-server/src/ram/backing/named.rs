use super::{Ram, file::open, owner};
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::path::Path;

impl Ram {
    /// Publish a fresh volatile instance in a private, shared tmpfs directory.
    pub fn create_named(dir: &Path) -> io::Result<Self> {
        let directory = File::open(dir)?;
        if !directory.metadata()?.is_dir()
            || unsafe { libc::flock(directory.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0
        {
            return Err(io::Error::other("RAM directory already owned or invalid"));
        }
        let _retired = super::file::drain_previous(dir)?;
        let pending = dir.join("ram.new");
        match std::fs::remove_file(&pending) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e),
        }
        let file = open(&pending, true)?;
        owner::claim(&file)?;
        std::fs::rename(pending, dir.join("ram"))?;
        Ok(Self {
            file,
            _directory: Some(directory),
            attached: false,
        })
    }

    /// Attach once to a live instance. Never reopen its name on subsequent I/O.
    pub fn attach(dir: &Path) -> io::Result<Self> {
        let file = open(&dir.join("ram"), false)?;
        owner::check(&file)?;
        Ok(Self {
            file,
            _directory: None,
            attached: true,
        })
    }
}
