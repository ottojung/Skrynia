use super::{DiskMode, Entry};
use std::os::fd::FromRawFd;

pub fn open_disk(
    root: &crate::fs::root::Root,
    rel: &std::path::Path,
    mode: DiskMode,
) -> Result<Entry, &'static str> {
    // Create/exclusive/truncate mutate the file at open time, so they
    // require a usable access mode; otherwise the mutation would happen
    // through a descriptor that can neither read nor write.
    if !mode.read && !mode.write && (mode.create || mode.exclusive || mode.truncate) {
        return Err("invalid");
    }
    let mut flags = libc::O_CLOEXEC | libc::O_NOFOLLOW | libc::O_NONBLOCK;
    // Linux O_RDONLY|O_TRUNC already checks write permission. Open it
    // read/write for ftruncate, but keep the requested guest permissions.
    if mode.read && (mode.write || mode.truncate) {
        flags |= libc::O_RDWR;
    } else if mode.write {
        flags |= libc::O_WRONLY;
    } else {
        flags |= libc::O_RDONLY;
    }
    if mode.create {
        flags |= libc::O_CREAT;
    }
    if mode.exclusive {
        flags |= libc::O_EXCL;
    }
    // Creation mode 0o666 is filtered by the host process umask, as in
    // ordinary POSIX open: the kernel imposes no protection policy on
    // files created inside the configured storage roots.
    let fd = super::super::root::rel::open_rel(root.fd(), rel, flags, 0o666)?;
    let file = unsafe { std::fs::File::from_raw_fd(std::os::fd::IntoRawFd::into_raw_fd(fd)) };
    let metadata = file.metadata().map_err(|_| "open")?;
    if !metadata.file_type().is_file() {
        return Err("unsupported");
    }
    let mutation = super::inode::mutation_lock(&metadata);
    if mode.truncate {
        let _guard = mutation.write().unwrap();
        file.set_len(0).map_err(|_| "open")?;
    }
    Ok(Entry {
        file,
        can_read: mode.read,
        can_write: mode.write,
        mutation,
    })
}
