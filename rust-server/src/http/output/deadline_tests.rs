use super::*;
use futures_util::StreamExt;
use tokio::time::{Duration, timeout};

#[tokio::test]
async fn idle_output_body_stops_at_deadline() {
    let (_tx, rx) = mpsc::channel(4);
    let deadline = Instant::now() + Duration::from_millis(50);
    let mut stream = body(Bytes::from_static(b"a"), rx, deadline).into_data_stream();
    assert_eq!(stream.next().await.unwrap().unwrap(), b"a"[..]);
    let next = timeout(Duration::from_secs(1), stream.next())
        .await
        .expect("response body must not hang past deadline")
        .unwrap();
    assert!(next.unwrap_err().to_string().contains("response deadline"));
    assert!(stream.next().await.is_none());
}
