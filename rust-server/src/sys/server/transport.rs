use std::time::Duration;

// Hyper 1.12 reserves one HeaderMap entry per parsed field before insertion.
// http 1.5 has 2^15 raw slots and a 3/4 usable load factor. Asking Hyper to
// parse more fields can panic in HeaderMap::reserve instead of returning a
// parse error. This is the pinned parser's representational constraint, not
// a wire-size budget. A future parser with fallible, dynamic insertion can
// also represent more repeated names.
pub(super) const HEADER_MAP_CAPACITY: usize = (1 << 15) * 3 / 4;

pub(super) fn builder() -> hyper::server::conn::http1::Builder {
    let mut builder = hyper::server::conn::http1::Builder::new();
    builder
        .header_read_timeout(None)
        .max_headers(HEADER_MAP_CAPACITY)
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
