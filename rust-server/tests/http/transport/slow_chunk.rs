use axum::{
    body::{Body, Bytes},
    http::StatusCode,
};
use futures_util::stream;
use http_body_util::BodyExt;
use libskrynia::http;
use std::io;
use tokio::time::Duration;
use tower::ServiceExt;

const ECHO: &str = include_str!("../../../test-fixtures/d2_echo.wat");

fn paced(parts: &'static [&'static [u8]], gap: Duration) -> Body {
    Body::from_stream(stream::unfold(
        (parts, 0usize),
        move |(parts, i)| async move {
            if i >= parts.len() {
                return None;
            }
            tokio::time::sleep(gap).await;
            Some((
                Ok::<_, io::Error>(Bytes::from_static(parts[i])),
                (parts, i + 1),
            ))
        },
    ))
}

#[tokio::test]
async fn slow_chunked_upload_completes() {
    let wasm = wat::parse_str(ECHO).unwrap();
    let app = http::router(super::kernel_with_wasm("skrynia-http-slow-chunk", &wasm));
    let parts: &'static [&'static [u8]] = &[b"a", b"b", b"c", b"d"];
    let req = super::chunked(paced(parts, Duration::from_millis(5)));
    let res = tokio::time::timeout(Duration::from_secs(10), app.oneshot(req))
        .await
        .expect("paced upload must complete")
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.into_body().collect().await.unwrap().to_bytes(),
        b"abcd"[..]
    );
}
