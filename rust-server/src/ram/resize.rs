use super::{
    MAX_RAM_BYTES, Ram,
    pages::{Page, Pages, SIZE},
};
use std::sync::atomic::Ordering;

impl Ram {
    pub fn truncate(&self, size: u64) -> Result<(), &'static str> {
        self.truncate_with(size, Pages::allocate)
    }

    pub(super) fn truncate_with(
        &self,
        size: u64,
        allocate: impl FnMut() -> Result<Page, &'static str>,
    ) -> Result<(), &'static str> {
        if size > MAX_RAM_BYTES {
            // Logical oversize beyond the i64 seek representation is a
            // range error (-6 via map_fs), not an allocation failure;
            // genuine page-allocation failure keeps reporting "nospace".
            return Err("overflow");
        }
        // Serialize size changes only. Retained pages are never copied or replaced.
        let _guard = self.resize.lock().unwrap();
        let old = self.len();
        if size < old {
            self.size.store(size, Ordering::SeqCst);
            self.pages.retain_below(size.div_ceil(SIZE));
            self.clear_tail(size);
        } else if size > old {
            let retained = old.div_ceil(SIZE);
            let needed = size.div_ceil(SIZE);
            // Pending pages stay out of range until all allocations succeed.
            if retained < needed
                && let Err(err) = self.pages.grow(retained, needed, allocate)
            {
                self.pages.retain_below(retained);
                return Err(err);
            }
            self.size.store(size, Ordering::SeqCst);
        }
        Ok(())
    }
    // Exclusive shard access waits for overlapping page spans; the atomic
    // stores below target page bytes, not the map, so Clippy's read-only
    // heuristic does not apply.
    #[allow(clippy::readonly_write_lock)]
    fn clear_tail(&self, end: u64) {
        let off = (end % SIZE) as usize;
        if off == 0 {
            return;
        }
        let shard = self.pages.shard(end / SIZE).write().unwrap();
        if let Some(page) = shard.get(Pages::slot(end / SIZE)) {
            for b in &page[off..] {
                b.store(0, Ordering::SeqCst);
            }
        }
    }
}
