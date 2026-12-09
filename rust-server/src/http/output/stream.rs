use super::{Bytes, Chunk, batch::batch, mpsc};

pub fn body(first: Bytes, receiver: mpsc::Receiver<Chunk>) -> axum::body::Body {
    let stream = futures_util::stream::unfold(
        (Some(first), Some(receiver), None),
        move |(first, receiver, pending)| async move {
            let mut rx = receiver?;
            if let Some(bytes) = first {
                return Some((Ok(bytes), (None, Some(rx), None)));
            }
            let next = match pending {
                Some(e) => Err(e),
                None => match rx.recv().await {
                    Some(v) => v,
                    None => return None,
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
