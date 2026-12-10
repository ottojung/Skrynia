use axum::body::Bytes;
use std::io::{self, Write};
use tokio::sync::mpsc;

pub type Chunk = io::Result<Bytes>;
pub const DATA_SLOTS: usize = 256;
const CHUNK_CAP: usize = 512;
pub struct Output(pub mpsc::Sender<Chunk>);

impl Write for Output {
    fn write(&mut self, src: &[u8]) -> io::Result<usize> {
        if src.is_empty() {
            return Ok(0);
        }
        let count = src.len().min(CHUNK_CAP);
        let chunk = Ok(chunk::bytes(&src[..count]));
        self.0.blocking_send(chunk).map_err(|_| closed())?;
        Ok(count)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn closed() -> io::Error {
    io::Error::new(io::ErrorKind::BrokenPipe, "response closed")
}

mod batch;
mod chunk;
mod stream;
pub use stream::body;
#[cfg(test)]
mod tests;
