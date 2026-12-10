use super::request;

#[tokio::test]
async fn ignored_chunk_extensions_do_not_accumulate_a_byte_budget() {
    let mut bytes = b"POST / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec();
    for chunk in [b'a', b'b', b'c'] {
        bytes.extend_from_slice(b"1;ext=");
        bytes.resize(bytes.len() + 12 * 1024, b'x');
        bytes.extend_from_slice(b"\r\n");
        bytes.push(chunk);
        bytes.extend_from_slice(b"\r\n");
    }
    bytes.extend_from_slice(b"0\r\n\r\n");
    let response = request(bytes).await;
    assert!(response.starts_with(b"HTTP/1.1 200"));
    assert!(response.ends_with(b"abc"));
}
