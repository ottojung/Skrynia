use super::kernel_with_wasm;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use libskrynia::http;
use tower::ServiceExt;

// Both native and HTTP entry points must execute under the same engine
// semantics. Depth far exceeds any native stack, so the interpreter's heap
// stack is what carries the frames.
fn deep_root(depth: i32) -> Vec<u8> {
    let text = format!(
        r#"(module
          (func $deep (param i32) (result i32)
            (if (result i32) (i32.eqz (local.get 0))
              (then (i32.const 0))
              (else
                (i32.add
                  (call $deep (i32.sub (local.get 0) (i32.const 1)))
                  (i32.const 1)))))
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (drop (call $deep (i32.const {depth})))
            (i32.const 0)))"#,
        depth = depth,
    );
    wat::parse_str(&text).unwrap()
}

#[tokio::test]
async fn deep_recursion_has_the_same_result_for_native_and_http_entry() {
    let kernel = kernel_with_wasm("skrynia-deep-stack", &deep_root(1048576));
    let expected = if kernel.invoke(&[]).is_ok() {
        StatusCode::OK
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    };
    let app = http::router(kernel);
    let req = Request::post("/").body(Body::empty()).unwrap();
    assert_eq!(app.oneshot(req).await.unwrap().status(), expected);
}
