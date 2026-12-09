use super::{Common, flow, input, output, pump, respond, worker};
use axum::{extract::Request, response::Response};
use tokio::sync::mpsc;

pub(super) async fn run(common: Common, request: Request) -> Response {
    let Common {
        kernel,
        workers,
        t,
        out_tx,
        out_rx,
        terminal,
    } = common;
    let (tx, rx) = mpsc::channel(2);
    let pump = tokio::spawn(pump::run(request.into_body(), tx, t.clone()));
    let worker_term = t.clone();
    let worker = worker::spawn(&workers, move || {
        kernel.invoke_stream(
            Box::new(input::Input::new(rx, worker_term)),
            Box::new(output::Output(out_tx)),
        )
    });
    tokio::spawn(flow::supervise(pump, worker, terminal));
    respond::response(out_rx, t).await
}
