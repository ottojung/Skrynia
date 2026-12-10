use super::request_with;

const LONG_NAME_LEN: usize = 70_000;

fn long_name() -> String {
    format!("x-{}", "a".repeat(LONG_NAME_LEN - 2))
}

#[tokio::test]
async fn request_header_name_beyond_former_max_is_accepted() {
    let name = long_name();
    let request = format!(
        "POST / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n{name}: v\r\nContent-Length: 3\r\n\r\nabc"
    )
    .into_bytes();
    let response = super::request(request).await;
    assert!(response.starts_with(b"HTTP/1.1 200"));
    assert!(response.ends_with(b"abc"));
}

#[tokio::test]
async fn response_header_name_beyond_former_max_is_encoded() {
    let name = axum::http::header::HeaderName::from_bytes(long_name().as_bytes()).unwrap();
    let expected = name.clone();
    let router = axum::Router::new().route(
        "/",
        axum::routing::any(move || {
            let name = name.clone();
            async move {
                let mut response = axum::response::Response::new(axum::body::Body::from("ok"));
                response
                    .headers_mut()
                    .insert(name, axum::http::HeaderValue::from_static("v"));
                response
            }
        }),
    );
    let request =
        b"POST / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"
            .to_vec();
    let response = request_with(router, request).await;
    assert!(response.starts_with(b"HTTP/1.1 200"));
    assert!(
        response
            .windows(expected.as_str().len())
            .any(|window| window == expected.as_str().as_bytes())
    );
}
