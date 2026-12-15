use std::fs::File;
use std::os::fd::AsRawFd;
use std::sync::atomic::AtomicU8;

// Only access through atomic bytes. The caller keeps a shared resize guard
// alive for the complete mapping lifetime.
pub(crate) struct Mapping {
    ptr: *mut libc::c_void,
    len: usize,
    skip: usize,
}

impl Mapping {
    pub(crate) fn new(file: &File, off: u64, len: usize) -> Result<Self, &'static str> {
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        let page = u64::try_from(page).map_err(|_| "io")?;
        if page == 0 {
            return Err("io");
        }
        let skip = (off % page) as usize;
        let len = len
            .checked_add(skip)
            .filter(|&n| n <= isize::MAX as usize)
            .ok_or("overflow")?;
        let aligned = i64::try_from(off - skip as u64).map_err(|_| "overflow")?;
        let ptr = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                aligned,
            )
        };
        if ptr == libc::MAP_FAILED {
            return Err("io");
        }
        Ok(Self { ptr, len, skip })
    }
    pub(crate) fn bytes(&self) -> &[AtomicU8] {
        unsafe {
            std::slice::from_raw_parts(
                self.ptr.cast::<AtomicU8>().add(self.skip),
                self.len - self.skip,
            )
        }
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        unsafe { libc::munmap(self.ptr, self.len) };
    }
}
