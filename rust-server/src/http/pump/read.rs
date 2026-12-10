use super::send;
use axum::body::{Body, Bytes};
use futures_util::StreamExt;
use std::io;
use tokio::sync::mpsc;

pub async fn run(
    body: Body,
    tx: mpsc::Sender<io::Result<Bytes>>,
    t: super::super::term::Term,
) -> io::Result<()> {
    let mut stream = body.into_data_stream();
    let mut on = true;
    loop {
        let Some(chunk) = stream.next().await else {
            return Ok(());
        };
        let b = match chunk {
            Ok(b) => b,
            Err(_) => return Err(send::stop(&t, io::Error::from(io::ErrorKind::BrokenPipe))),
        };
        for part in b.chunks(64 * 1024) {
            if !on {
                continue;
            }
            match send::part(&tx, Bytes::copy_from_slice(part)).await {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => on = false,
                Err(e) => return Err(send::stop(&t, e)),
            }
        }
    }
}
