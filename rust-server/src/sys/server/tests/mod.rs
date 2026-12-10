mod extensions;
mod header;
mod headers;
mod uri;

use super::transport;
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

async fn echo(bytes: axum::body::Bytes) -> axum::body::Bytes {
    bytes
}

async fn request(request: Vec<u8>) -> Vec<u8> {
    let router = axum::Router::new().route("/", axum::routing::any(echo));
    request_with(router, request).await
}

async fn request_with(router: axum::Router, request: Vec<u8>) -> Vec<u8> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
    let server = tokio::spawn(transport::serve(listener, router, async move {
        let _ = stop_rx.await;
    }));
    let mut client = tokio::net::TcpStream::connect(addr).await.unwrap();
    let response = tokio::time::timeout(Duration::from_secs(8), async {
        let _ = client.write_all(&request).await;
        let mut response = Vec::new();
        client.read_to_end(&mut response).await.unwrap();
        response
    })
    .await
    .unwrap();
    stop_tx.send(()).unwrap();
    tokio::time::timeout(Duration::from_secs(5), server)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    response
}
