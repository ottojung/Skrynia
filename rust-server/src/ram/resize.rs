use super::{
    Ram,
    pages::{Page, Pages, SIZE},
};
use std::sync::atomic::Ordering;

impl Ram {
    pub(crate) fn truncate_bounded(&self, bounds: crate::fs::Bounds) -> Result<(), &'static str> {
        self.truncate_with(bounds, Pages::allocate)
    }
    pub(super) fn truncate_with(
        &self,
        bounds: crate::fs::Bounds,
        allocate: impl FnMut() -> Result<Page, &'static str>,
    ) -> Result<(), &'static str> {
        // Keep the length check and the size change in the same critical section.
        let _guard = self.resize.lock().unwrap();
        let old = self.len();
        let size = bounds.clamp(old);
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
