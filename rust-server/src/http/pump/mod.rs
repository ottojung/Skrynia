mod read;
mod send;
use axum::body::{Body, Bytes};
use std::io;
use tokio::sync::mpsc;

pub async fn run(
    body: Body,
    tx: mpsc::Sender<io::Result<Bytes>>,
    t: super::term::Term,
) -> io::Result<()> {
    read::run(body, tx, t).await
}
