use super::kernel_with_wasm;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use libskrynia::http;
use tower::ServiceExt;

// Both native and HTTP entry points must execute under the same engine
// semantics, including failure from an exhausted engine stack.
fn deep_root(depth: i32) -> Vec<u8> {
    let mut sets = String::new();
    let mut sum = String::from("(i64.const 0)");
    for i in 1..=64 {
        sets.push_str(&format!("(local.set {i} (i64.extend_i32_s (local.get 0)))"));
        sum = format!("(i64.add (local.get {i}) {sum})");
    }
    let text = format!(
        r#"(module
          (func $deep (param i32) (result i32) (local {locals})
            (if (result i32) (i32.eqz (local.get 0))
              (then (i32.const 0))
              (else {sets}
                (i32.wrap_i64 (i64.add (i64.extend_i32_s (call $deep (i32.sub (local.get 0) (i32.const 1)))) {sum})))))
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (drop (call $deep (i32.const {depth}))) (i32.const 0)))"#,
        locals = "i64 ".repeat(64),
        sets = sets,
        sum = sum,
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
