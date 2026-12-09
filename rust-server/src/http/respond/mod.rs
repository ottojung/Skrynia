use super::{output, output::Chunk, term};
use axum::{
    http::{StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};
use reject::rejected;
use std::io;
use tokio::sync::mpsc;

pub async fn response(mut receiver: mpsc::Receiver<Chunk>, t: term::Term) -> Response {
    let first = receiver.recv().await;
    if let Some(code) = rejected(&t) {
        return code.into_response();
    }
    match first {
        Some(Ok(bytes)) => (
            StatusCode::OK,
            [(CONTENT_TYPE, "application/octet-stream")],
            output::body(bytes, receiver),
        )
            .into_response(),
        Some(Err(e)) if e.kind() == io::ErrorKind::BrokenPipe => {
            StatusCode::BAD_REQUEST.into_response()
        }
        Some(Err(_)) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        None => StatusCode::OK.into_response(),
    }
}

mod reject;
#[cfg(test)]
mod tests;
