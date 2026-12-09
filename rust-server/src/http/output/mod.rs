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
        match self.0.try_send(chunk) {
            Ok(()) => Ok(count),
            Err(mpsc::error::TrySendError::Closed(_)) => Err(closed()),
            Err(mpsc::error::TrySendError::Full(chunk)) => {
                tokio::runtime::Handle::current()
                    .block_on(self.0.send(chunk))
                    .map_err(|_| closed())?;
                Ok(count)
            }
        }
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
