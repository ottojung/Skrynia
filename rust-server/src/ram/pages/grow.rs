use super::{Page, Pages, SIZE};
use std::sync::atomic::AtomicU8;

impl Pages {
    pub fn grow(
        &self,
        start: u64,
        end: u64,
        mut allocate: impl FnMut() -> Result<Page, &'static str>,
    ) -> Result<(), &'static str> {
        for (i, shard) in self.0.iter().enumerate() {
            let len = usize::try_from(Self::count(end, i)).map_err(|_| "nospace")?;
            let mut pages = shard.write().unwrap();
            let pending = len - pages.len();
            pages.try_reserve(pending).map_err(|_| "nospace")?;
        }
        for index in start..end {
            let page = allocate()?;
            self.shard(index).write().unwrap().push(page);
        }
        Ok(())
    }
    pub fn allocate() -> Result<Page, &'static str> {
        let mut page = Vec::new();
        page.try_reserve_exact(SIZE as usize)
            .map_err(|_| "nospace")?;
        page.resize_with(SIZE as usize, || AtomicU8::new(0));
        Ok(page)
    }
}
