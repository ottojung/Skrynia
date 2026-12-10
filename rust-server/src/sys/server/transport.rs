use std::time::Duration;

pub(super) fn builder() -> hyper::server::conn::http1::Builder {
    let mut builder = hyper::server::conn::http1::Builder::new();
    builder
        .header_read_timeout(None)
        .max_header_size(isize::MAX as usize)
        .max_buf_size(isize::MAX as usize)
        .writev(true);
    builder
}

pub(super) async fn serve(
    listener: tokio::net::TcpListener,
    router: axum::Router,
    shutdown: impl std::future::Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let (signal_tx, signal_rx) = tokio::sync::watch::channel(());
    tokio::spawn(async move {
        shutdown.await;
        drop(signal_rx);
    });
    let connections = tokio_util::task::TaskTracker::new();
    loop {
        tokio::select! {
            _ = signal_tx.closed() => break,
            accepted = listener.accept() => match accepted {
                Ok((io, _remote)) => {
                    let token = connections.token();
                    let signal = signal_tx.clone();
                    let router = router.clone();
                    tokio::spawn(async move {
                        let _token = token;
                        super::connection::serve(io, router, signal).await;
                    });
                }
                Err(_) => tokio::time::sleep(Duration::from_secs(1)).await,
            },
        }
    }
    drop(listener);
    connections.close();
    connections.wait().await;
    Ok(())
}
