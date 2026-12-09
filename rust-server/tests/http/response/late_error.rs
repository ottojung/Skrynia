use super::kernel_with_wasm;
use axum::{
    body::{Body, Bytes},
    http::{HeaderValue, Request, StatusCode, header::TRANSFER_ENCODING},
};
use futures_util::{StreamExt, stream};
use libskrynia::http;
use std::io;
use tower::ServiceExt;

#[tokio::test]
async fn chunked_error_after_early_output_preserves_partial_output() {
    let wasm = wat::parse_str(include_str!(
        "../../../test-fixtures/stream_early_output.wat"
    ))
    .unwrap();
    let app = http::router(kernel_with_wasm("skrynia-chunked-late-error", &wasm));
    let (tx, rx) = tokio::sync::mpsc::channel::<()>(1);
    let parts = stream::unfold((0u8, rx), |(n, mut rx)| async move {
        match n {
            0 => Some((
                Ok::<Bytes, io::Error>(Bytes::from_static(b"request")),
                (1, rx),
            )),
            1 => {
                let _ = rx.recv().await;
                Some((Err(io::Error::other("late body error")), (2, rx)))
            }
            _ => None,
        }
    });
    let mut request = Request::post("/").body(Body::from_stream(parts)).unwrap();
    request
        .headers_mut()
        .insert(TRANSFER_ENCODING, HeaderValue::from_static("chunked"));
    let res = app.oneshot(request).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let mut body = res.into_body().into_data_stream();
    assert_eq!(body.next().await.unwrap().unwrap(), b"A"[..]);
    tx.send(()).await.unwrap();
    assert!(body.next().await.unwrap().is_err());
    assert!(body.next().await.is_none());
}
