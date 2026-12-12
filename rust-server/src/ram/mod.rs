use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
mod bytes;
#[cfg(test)]
mod concurrent;
mod io;
mod pages;
#[cfg(test)]
mod regrow;
mod resize;
#[cfg(test)]
mod retained;
#[cfg(test)]
mod tests;

#[derive(Debug, Default)]
pub struct Ram {
    size: AtomicU64,
    pages: pages::Pages,
    resize: Mutex<()>,
}

impl Ram {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn truncate(&self, min: i64, max: i64) -> Result<(), &'static str> {
        self.truncate_bounded(crate::fs::Bounds::new(min, max)?)
    }
    pub fn len(&self) -> u64 {
        self.size.load(Ordering::SeqCst)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
