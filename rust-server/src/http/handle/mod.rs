mod stream;
mod worker;
use super::{flow, input, output, pump, respond, router::App, term};
use axum::{
    extract::{Request, State},
    http::{Method, StatusCode},
    response::IntoResponse,
};
use std::sync::Arc;
use tokio::sync::mpsc;

pub(super) struct Common {
    kernel: Arc<crate::boot::Kernel>,
    workers: tokio_util::task::TaskTracker,
    t: term::Term,
    out_tx: mpsc::Sender<output::Chunk>,
    out_rx: mpsc::Receiver<output::Chunk>,
    terminal: mpsc::OwnedPermit<output::Chunk>,
}

pub(super) async fn handle(State(app): State<App>, request: Request) -> impl IntoResponse {
    if request.method() != Method::POST || request.uri().path() != "/" {
        return StatusCode::NOT_FOUND.into_response();
    }
    let (out_tx, out_rx) = mpsc::channel(output::DATA_SLOTS + 1);
    let common = Common {
        kernel: app.kernel,
        workers: app.workers,
        t: term::new(),
        terminal: out_tx.clone().try_reserve_owned().expect("fresh queue"),
        out_tx,
        out_rx,
    };
    stream::run(common, request).await
}
