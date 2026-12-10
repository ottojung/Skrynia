use super::request;

#[tokio::test]
async fn header_block_beyond_old_wire_budget_is_accepted() {
    let mut bytes = b"POST / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n".to_vec();
    for i in 0..1000 {
        bytes.extend_from_slice(format!("x-h-{i}: v\r\n").as_bytes());
    }
    bytes.extend_from_slice(b"x-large: ");
    bytes.resize(bytes.len() + 17 * 1024 * 1024, b'x');
    bytes.extend_from_slice(b"\r\nContent-Length: 3\r\n\r\nabc");
    let response = request(bytes).await;
    assert!(response.starts_with(b"HTTP/1.1 200"));
    assert!(response.ends_with(b"abc"));
}

#[tokio::test]
async fn chunked_trailers_beyond_old_defaults_are_accepted() {
    let mut bytes = b"POST / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nTransfer-Encoding: chunked\r\nTrailer: X-Large\r\n\r\n3\r\nabc\r\n0\r\n".to_vec();
    for i in 0..25_000 {
        bytes.extend_from_slice(format!("x-t: {i}\r\n").as_bytes());
    }
    bytes.extend_from_slice(b"X-Large: ");
    bytes.resize(bytes.len() + 20 * 1024, b'x');
    bytes.extend_from_slice(b"\r\n\r\n");
    let response = request(bytes).await;
    assert!(response.starts_with(b"HTTP/1.1 200"));
    assert!(response.ends_with(b"abc"));
}

#[tokio::test]
async fn repeated_header_names_beyond_map_entries_are_accepted() {
    let mut bytes = b"POST / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n".to_vec();
    for _ in 0..24_577 {
        bytes.extend_from_slice(b"x-a: v\r\n");
    }
    bytes.extend_from_slice(b"Content-Length: 0\r\n\r\n");
    let response = request(bytes).await;
    assert!(response.starts_with(b"HTTP/1.1 200"));
}

#[tokio::test]
async fn distinct_header_names_beyond_old_map_capacity_are_accepted() {
    let mut bytes = b"POST / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n".to_vec();
    for i in 0..30_000 {
        bytes.extend_from_slice(format!("x-h-{i}: v\r\n").as_bytes());
    }
    bytes.extend_from_slice(b"Content-Length: 0\r\n\r\n");
    let response = request(bytes).await;
    assert!(response.starts_with(b"HTTP/1.1 200"));
}
