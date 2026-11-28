use super::{Bytes, Chunk, mpsc};

const BATCH: usize = 128;

pub(super) fn batch(
    first: Bytes,
    rx: &mut mpsc::Receiver<Chunk>,
) -> (Bytes, Option<std::io::Error>) {
    let mut joined: Option<Vec<u8>> = None;
    let mut error = None;
    for _ in 1..BATCH {
        match rx.try_recv() {
            Ok(Ok(bytes)) => {
                let out = joined.get_or_insert_with(|| first.to_vec());
                out.extend_from_slice(&bytes);
            }
            Ok(Err(e)) => {
                error = Some(e);
                break;
            }
            Err(_) => break,
        }
    }
    (joined.map_or(first, Bytes::from), error)
}
