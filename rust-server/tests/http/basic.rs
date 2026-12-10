use axum::body::Body;
use axum::http::{Request, StatusCode};
use libskrynia::{boot, http};
use std::fs;
use tower::ServiceExt;

pub(super) fn kernel_with_wasm(name: &str, wasm: &[u8]) -> boot::Kernel {
    // Parallel HTTP tests must never remove another test's live root.
    let dir = std::env::temp_dir().join(format!(
        "{name}-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let wasm_path = dir.join("root.wasm");
    let op = dir.join("operator");
    let usr = dir.join("user");
    fs::create_dir_all(&op).unwrap();
    fs::create_dir_all(&usr).unwrap();
    fs::write(&wasm_path, wasm).unwrap();
    boot::Kernel::start(&wasm_path, &op, &usr).unwrap()
}

fn stub_kernel(name: &str) -> boot::Kernel {
    kernel_with_wasm(
        name,
        wat::parse_str(include_str!("../../test-fixtures/root_stub.wat"))
            .unwrap()
            .as_slice(),
    )
}

#[tokio::test]
async fn rejects_non_post_and_other_paths() {
    let app = http::router(stub_kernel("skrynia-v3-http-routes"));
    let req = Request::get("/").body(Body::empty()).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let req = Request::post("/other").body(Body::empty()).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let target = format!("/{}?q={}", "a".repeat(70_000), "b".repeat(70_000));
    let req = Request::post(target).body(Body::empty()).unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn post_root_with_valid_abi() {
    let app = http::router(stub_kernel("skrynia-v3-http-post"));
    let req = Request::post("/").body(Body::from("hi")).unwrap();
    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}
