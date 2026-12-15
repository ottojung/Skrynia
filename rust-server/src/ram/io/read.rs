use super::Ram;
use std::sync::atomic::Ordering;

impl Ram {
    pub fn read(&self, off: u64, dst: &mut [u8]) -> Result<usize, &'static str> {
        if dst.is_empty() {
            return Ok(0);
        }
        match self.span(off, dst.len(), |cells, _, n| {
            for (byte, cell) in dst.iter_mut().zip(cells) {
                *byte = cell.load(Ordering::SeqCst);
            }
            n
        }) {
            Err("oob") => Ok(0),
            result => result,
        }
    }
}
