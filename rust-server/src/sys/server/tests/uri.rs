const LONG_COMPONENT: usize = 70_000;

#[tokio::test]
async fn request_target_beyond_former_max_is_routed_not_rejected() {
    let target = format!(
        "/{}?q={}",
        "a".repeat(LONG_COMPONENT),
        "b".repeat(LONG_COMPONENT)
    );
    let request = format!(
        "POST {} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
        target
    )
    .into_bytes();
    let response = super::request(request).await;
    assert!(response.starts_with(b"HTTP/1.1 404"));
}
