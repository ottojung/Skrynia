use axum::body::Bytes;
use std::io;
use tokio::sync::mpsc;

pub async fn part(tx: &mpsc::Sender<io::Result<Bytes>>, b: Bytes) -> io::Result<()> {
    tx.send(Ok(b))
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "input closed"))
}
pub fn stop(t: &super::super::term::Term, e: io::Error) -> io::Error {
    super::super::term::set(t, &e);
    e
}
