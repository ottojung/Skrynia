use super::kernel_with_wasm;
use axum::{
    body::{Body, Bytes},
    http::{HeaderValue, Request, StatusCode, header::TRANSFER_ENCODING},
};
use futures_util::stream;
use http_body_util::BodyExt;
use libskrynia::http;
use std::io;
use tower::ServiceExt;

const COUNT: &str = r#"(module (import "skrynia_v3_1" "read" (func $read (param i32 i64 i64) (result i64))) (import "skrynia_v3_1" "write" (func $write (param i32 i64 i64) (result i64))) (memory (export "memory") 1)
(func (export "skrynia_main") (param $in i32) (param $out i32) (result i32) (local $total i64) (local $n i64) (block $done (loop $again (local.set $n (call $read (local.get $in) (i64.const 0) (i64.const 65536))) (if (i64.lt_s (local.get $n) (i64.const 0)) (then (return (i32.wrap_i64 (local.get $n))))) (local.set $total (i64.add (local.get $total) (local.get $n))) (br_if $again (i64.gt_s (local.get $n) (i64.const 0))))) (i64.store (i32.const 0) (local.get $total)) (if (i64.ne (call $write (local.get $out) (i64.const 0) (i64.const 8)) (i64.const 8)) (then (return (i32.const -9)))) (i32.const 0)))"#;
const TOTAL: u64 = 17 * 1024 * 1024;

#[tokio::test]
async fn large_chunked_and_known_length_bodies_are_fully_consumed() {
    let wasm = wat::parse_str(COUNT).unwrap();
    let app = http::router(kernel_with_wasm("v3-large-body", &wasm));
    let parts: Vec<Result<Bytes, io::Error>> = (0..17)
        .map(|_| Ok(Bytes::from(vec![b'Z'; 1 << 20])))
        .collect();
    let mut chunked_req = Request::post("/")
        .body(Body::from_stream(stream::iter(parts)))
        .unwrap();
    chunked_req
        .headers_mut()
        .insert(TRANSFER_ENCODING, HeaderValue::from_static("chunked"));
    let res = app.clone().oneshot(chunked_req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let out = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(out.as_ref(), TOTAL.to_le_bytes().as_slice());
    let req = Request::post("/")
        .header("content-length", TOTAL.to_string())
        .body(Body::from(vec![b'Z'; TOTAL as usize]))
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let out = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(out.as_ref(), TOTAL.to_le_bytes().as_slice());
}
