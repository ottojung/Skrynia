use super::{Pages, Ram, SIZE};
use std::sync::atomic::AtomicU8;

impl Ram {
    // Holding only the relevant shard protects the page from concurrent shrink.
    pub(crate) fn span<T>(
        &self,
        off: u64,
        cap: usize,
        use_page: impl FnOnce(&[AtomicU8], usize, usize) -> T,
    ) -> Result<T, &'static str> {
        let index = off / SIZE;
        let within = (off % SIZE) as usize;
        let pages = self.pages.shard(index).read().unwrap();
        let len = self.len();
        if off >= len {
            return Err("oob");
        }
        let n = (len - off).min(SIZE - within as u64).min(cap as u64) as usize;
        Ok(use_page(&pages[Pages::slot(index)], within, n))
    }
}
