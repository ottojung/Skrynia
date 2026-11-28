use super::{output, output::Chunk, term};
use axum::{
    http::{StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};
use reject::rejected;
use std::io;
use tokio::{
    sync::mpsc,
    time::{Instant, timeout_at},
};

pub async fn response(
    mut receiver: mpsc::Receiver<Chunk>,
    t: term::Term,
    deadline: Instant,
) -> Response {
    let first = match timeout_at(deadline, receiver.recv()).await {
        Ok(first) => first,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };
    if let Some(code) = rejected(&t) {
        return code.into_response();
    }
    match first {
        Some(Ok(bytes)) => (
            StatusCode::OK,
            [(CONTENT_TYPE, "application/octet-stream")],
            output::body(bytes, receiver, deadline),
        )
            .into_response(),
        Some(Err(e)) if e.kind() == io::ErrorKind::InvalidData => {
            StatusCode::PAYLOAD_TOO_LARGE.into_response()
        }
        Some(Err(e))
            if matches!(
                e.kind(),
                io::ErrorKind::BrokenPipe | io::ErrorKind::TimedOut
            ) =>
        {
            StatusCode::BAD_REQUEST.into_response()
        }
        Some(Err(_)) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        None => StatusCode::OK.into_response(),
    }
}

mod reject;
#[cfg(test)]
mod tests;
