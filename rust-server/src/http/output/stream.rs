use super::{Bytes, Chunk, batch::batch, mpsc};
use tokio::time::{Instant, timeout_at};

pub fn body(first: Bytes, receiver: mpsc::Receiver<Chunk>, deadline: Instant) -> axum::body::Body {
    let stream = futures_util::stream::unfold(
        (Some(first), Some(receiver), None),
        move |(first, receiver, pending)| async move {
            let mut rx = receiver?;
            if Instant::now() >= deadline {
                return Some((Err(super::deadline()), (None, None, None)));
            }
            if let Some(bytes) = first {
                return Some((Ok(bytes), (None, Some(rx), None)));
            }
            let next = match pending {
                Some(e) => Err(e),
                None => match timeout_at(deadline, rx.recv()).await {
                    Ok(Some(v)) => v,
                    Ok(None) => return None,
                    Err(_) => return Some((Err(super::deadline()), (None, None, None))),
                },
            };
            match next {
                Ok(bytes) => {
                    let (chunk, error) = batch(bytes, &mut rx);
                    Some((Ok(chunk), (None, Some(rx), error)))
                }
                Err(e) => Some((Err(e), (None, None, None))),
            }
        },
    );
    axum::body::Body::from_stream(stream)
}
