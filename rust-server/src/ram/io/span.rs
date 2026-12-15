use super::{Mapping, Ram, access};
use std::sync::atomic::AtomicU8;

impl Ram {
    // Full-range access for providers: validate before executing side effects
    // and keep the shared resize lock until the callback returns.
    pub fn with_range<T>(
        &self,
        off: u64,
        len: usize,
        f: impl FnOnce(&[AtomicU8]) -> T,
    ) -> Result<T, &'static str> {
        let file = access(self, false)?;
        let size = file.metadata().map_err(|_| "io")?.len();
        if off.checked_add(len as u64).ok_or("overflow")? > size {
            return Err("oob");
        }
        if len == 0 {
            return Ok(f(&[]));
        }
        let map = Mapping::new(&file, off, len)?;
        Ok(f(map.bytes()))
    }

    pub(crate) fn span<T>(
        &self,
        off: u64,
        cap: usize,
        f: impl FnOnce(&[AtomicU8], usize, usize) -> T,
    ) -> Result<T, &'static str> {
        let file = access(self, false)?;
        let len = file.metadata().map_err(|_| "io")?.len();
        if off >= len {
            return Err("oob");
        }
        let n = (len - off).min(cap as u64) as usize;
        if n == 0 {
            return Ok(f(&[], 0, 0));
        }
        let map = Mapping::new(&file, off, n)?;
        Ok(f(map.bytes(), 0, n))
    }
}
