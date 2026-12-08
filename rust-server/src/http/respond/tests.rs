use super::*;
use tokio::time::timeout;

async fn status_of(first: Chunk, t: term::Term) -> StatusCode {
    let (tx, rx) = mpsc::channel(2);
    tx.send(first).await.unwrap();
    drop(tx);
    let deadline = Instant::now() + std::time::Duration::from_secs(1);
    response(rx, t, deadline).await.status()
}

#[tokio::test]
async fn idle_worker_does_not_block_first_response_past_deadline() {
    let (_tx, rx) = mpsc::channel(2);
    let deadline = Instant::now() + std::time::Duration::from_millis(50);
    let response = timeout(
        std::time::Duration::from_secs(1),
        response(rx, term::new(), deadline),
    )
    .await
    .expect("response must not wait forever for an idle worker");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn output_invalid_data_maps_to_payload_too_large() {
    let s = status_of(
        Err(io::Error::from(io::ErrorKind::InvalidData)),
        term::new(),
    )
    .await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn output_broken_pipe_maps_to_bad_request() {
    let s = status_of(Err(io::Error::from(io::ErrorKind::BrokenPipe)), term::new()).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rejected_term_invalid_data_maps_to_payload_too_large() {
    let t = term::new();
    term::set(&t, &io::Error::from(io::ErrorKind::InvalidData));
    assert_eq!(
        status_of(Ok(vec![1].into()), t).await,
        StatusCode::PAYLOAD_TOO_LARGE
    );
}
