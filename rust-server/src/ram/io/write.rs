use super::Ram;
use std::sync::atomic::Ordering;

impl Ram {
    pub fn write(&self, off: u64, src: &[u8]) -> Result<usize, &'static str> {
        if src.is_empty() {
            return Ok(0);
        }
        self.span(off, src.len(), |cells, _, n| {
            for (cell, byte) in cells.iter().zip(src) {
                cell.store(*byte, Ordering::SeqCst);
            }
            n
        })
    }
}
