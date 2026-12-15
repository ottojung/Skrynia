use super::{Ram, backing::access};
use std::fs::File;
use std::os::fd::AsRawFd;

fn allocate(file: &File, old: u64, size: u64) -> Result<(), &'static str> {
    let off = i64::try_from(old).map_err(|_| "overflow")?;
    let len = i64::try_from(size - old).map_err(|_| "overflow")?;
    // Reserve tmpfs pages before exposing length. No sparse first-write
    // allocations that could fault after a successful truncate.
    if unsafe { libc::fallocate(file.as_raw_fd(), libc::FALLOC_FL_KEEP_SIZE, off, len) } != 0 {
        return Err("nospace");
    }
    Ok(())
}

impl Ram {
    pub(crate) fn truncate_bounded(&self, bounds: crate::fs::Bounds) -> Result<(), &'static str> {
        // A clamp that changes nothing linearizes at this shared length
        // observation. It need not wait for an unrelated provider call.
        {
            let file = access(self, false)?;
            let size = file.metadata().map_err(|_| "io")?.len();
            if bounds.clamp(size) == size {
                return Ok(());
            }
        }
        self.truncate_with(bounds, allocate)
    }
    pub(super) fn truncate_with(
        &self,
        bounds: crate::fs::Bounds,
        allocate: impl FnOnce(&File, u64, u64) -> Result<(), &'static str>,
    ) -> Result<(), &'static str> {
        let file = access(self, true)?;
        let old = file.metadata().map_err(|_| "io")?.len();
        let size = bounds.clamp(old);
        if size == old {
            return Ok(());
        }
        i64::try_from(size).map_err(|_| "overflow")?;
        if size > old {
            if let Err(error) = allocate(&file, old, size) {
                // Some filesystems may have reserved part of the range.
                // Discard backing beyond the unchanged logical end.
                file.set_len(old).map_err(|_| "io")?;
                return Err(error);
            }
        }
        file.set_len(size).map_err(|_| "io")
    }
}
