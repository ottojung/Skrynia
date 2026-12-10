mod fixture;
mod flow;
mod slow_chunk;
use super::kernel_with_wasm;
use axum::{
    body::Body,
    http::{HeaderValue, Request, header::TRANSFER_ENCODING},
};

pub(super) fn chunked(body: Body) -> Request<Body> {
    let mut r = Request::post("/").body(body).unwrap();
    r.headers_mut()
        .insert(TRANSFER_ENCODING, HeaderValue::from_static("chunked"));
    r
}
