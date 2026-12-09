use super::*;
use axum::body::Bytes;
use tokio::time::{Duration, timeout};

#[tokio::test]
async fn response_waits_for_the_first_worker_chunk() {
    let (tx, rx) = mpsc::channel(2);
    let pending = tokio::spawn(response(rx, term::new()));
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(!pending.is_finished(), "no output or outcome yet");
    tx.send(Ok(Bytes::from_static(b"x"))).await.unwrap();
    let response = timeout(Duration::from_secs(1), pending)
        .await
        .expect("first chunk must commit the response")
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}
