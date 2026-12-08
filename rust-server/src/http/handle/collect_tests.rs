use super::term;
use super::*;
use axum::body::Body;
use futures_util::stream;
use std::io;

#[tokio::test(start_paused = true)]
async fn request_total_bounds_chunked_preflight() {
    let t = term::new();
    let parts = stream::unfold(0u8, |n| async move {
        if n >= 3 {
            return None;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
        Some((Ok::<Bytes, io::Error>(Bytes::from_static(b"x")), n + 1))
    });
    let body = Body::from_stream(parts);
    let task = tokio::spawn(async move {
        buffered(
            body,
            1024,
            Duration::from_secs(5),
            Instant::now() + Duration::from_secs(1),
            &t,
        )
        .await
    });
    for _ in 0..4 {
        tokio::time::advance(Duration::from_secs(1)).await;
        tokio::task::yield_now().await;
    }
    assert_eq!(task.await.unwrap(), Err(Reject::BadRequest));
}

async fn run(items: Vec<Result<Bytes, io::Error>>, max: usize) -> Result<Bytes, Reject> {
    let t = term::new();
    let body = Body::from_stream(stream::iter(items));
    let end = Instant::now() + Duration::from_secs(5);
    buffered(body, max, Duration::from_secs(5), end, &t).await
}

#[tokio::test(start_paused = true)]
async fn oversized_chunked_preflight_is_too_large() {
    let r = run(vec![Ok(Bytes::from_static(b"12345"))], 4).await;
    assert_eq!(r, Err(Reject::TooLarge));
}

#[tokio::test(start_paused = true)]
async fn stream_error_chunked_preflight_is_bad_request() {
    let r = run(vec![Err(io::Error::other("boom"))], 1024).await;
    assert_eq!(r, Err(Reject::BadRequest));
}
