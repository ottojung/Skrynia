use super::*;
use tokio::time::timeout;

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
