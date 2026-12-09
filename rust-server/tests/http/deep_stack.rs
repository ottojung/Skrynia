use super::kernel_with_wasm;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use libskrynia::http;
use tower::ServiceExt;

// Each recursion level keeps at least a native frame on the wasm stack;
// depth 1048576 therefore consumes multiple MiB, far beyond Wasmtime's
// former 512 KiB default guard and far below the derived guard.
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

async fn status(depth: i32, name: &str) -> StatusCode {
    let app = http::router(kernel_with_wasm(name, &deep_root(depth)));
    let req = Request::post("/").body(Body::empty()).unwrap();
    app.oneshot(req).await.unwrap().status()
}

#[tokio::test]
async fn wasm_stack_beyond_former_dependency_default_executes_on_worker() {
    assert_eq!(status(1048576, "skrynia-deep-stack").await, StatusCode::OK);
}
