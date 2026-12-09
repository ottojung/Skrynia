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
async fn chunked_early_output_is_available_before_request_eof() {
    let wasm = wat::parse_str(include_str!(
        "../../../test-fixtures/stream_early_output.wat"
    ))
    .unwrap();
    let app = http::router(kernel_with_wasm("skrynia-chunked-early", &wasm));
    let (tx, rx) = tokio::sync::mpsc::channel::<Bytes>(2);
    let input = stream::unfold(rx, |mut r| async move {
        r.recv().await.map(|b| (Ok::<Bytes, io::Error>(b), r))
    });
    let mut request = Request::post("/").body(Body::from_stream(input)).unwrap();
    request
        .headers_mut()
        .insert(TRANSFER_ENCODING, HeaderValue::from_static("chunked"));
    let res = tokio::time::timeout(std::time::Duration::from_secs(2), app.oneshot(request))
        .await
        .expect("chunked output must not await request EOF")
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let mut body = res.into_body().into_data_stream();
    assert_eq!(body.next().await.unwrap().unwrap(), b"A"[..]);
    tx.send(Bytes::from_static(b"request")).await.unwrap();
    drop(tx);
    assert_eq!(body.next().await.unwrap().unwrap(), b"B"[..]);
    assert!(body.next().await.is_none());
}
