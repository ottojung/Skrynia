use super::transport;
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

async fn ok() -> &'static str {
    "ok"
}

#[tokio::test]
async fn header_block_beyond_hyper_defaults_is_accepted() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
    let server = tokio::spawn(transport::serve(
        listener,
        axum::Router::new().route("/", axum::routing::any(ok)),
        async move {
            let _ = stop_rx.await;
        },
    ));
    let mut request = Vec::new();
    request.extend_from_slice(b"POST / HTTP/1.1\r\nHost: 127.0.0.1\r\n");
    for i in 0..1000 {
        request.extend_from_slice(format!("x-h-{i}: v\r\n").as_bytes());
    }
    request.extend_from_slice(b"x-large: ");
    request.resize(request.len() + 600_000, b'x');
    request.extend_from_slice(b"\r\nContent-Length: 0\r\n\r\n");
    let mut client = tokio::net::TcpStream::connect(addr).await.unwrap();
    client.write_all(&request).await.unwrap();
    let mut response = Vec::new();
    let mut chunk = [0u8; 8192];
    let read = async {
        while !response.ends_with(b"ok") {
            let n = client.read(&mut chunk).await.unwrap();
            if n == 0 {
                break;
            }
            response.extend_from_slice(&chunk[..n]);
        }
    };
    tokio::time::timeout(Duration::from_secs(5), read)
        .await
        .unwrap();
    assert!(response.starts_with(b"HTTP/1.1 200"));
    stop_tx.send(()).unwrap();
    tokio::time::timeout(Duration::from_secs(5), server)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
}
