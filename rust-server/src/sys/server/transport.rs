use std::time::Duration;

// One host-memory bound for a single HTTP/1 header block, from which every
// Hyper cap below is derived. Hyper 1.12 preallocates its per-request header
// slots before parsing: 64 bytes per permitted header (a 32-byte
// httparse::Header plus a 32-byte HeaderIndices), so a count taken from a
// representational maximum would request an allocation no host can satisfy
// for a one-byte request. Deriving the count so the slot allocation itself
// never exceeds the wire budget bounds both allocations by one value.
// No Timer is installed
// (TokioExecutor is an executor only) and header_read_timeout(None) is set
// explicitly, so no header-read deadline exists even if a timer is ever
// added. These are diagnosed host-memory bounds of this parser design,
// documented in docs/v3/target-abi.md; they are not the 100-header /
// ~408 KiB dependency defaults axum::serve used to impose. Hyper-util's
// auto builder exposes no max_header_size, so chunked trailers keep
// Hyper's 16 KiB trailer default and a header block that arrives complete
// in one read rests on the same buffer strategy; both residuals are
// recorded in docs/v3/target-abi.md rather than hidden.
const HEADER_WIRE_BYTES: usize = 16 * 1024 * 1024;
const HEADER_SLOT_BYTES: usize = 64;
const MAX_HEADERS: usize = HEADER_WIRE_BYTES / HEADER_SLOT_BYTES;

pub(super) fn builder() -> hyper_util::server::conn::auto::Builder<hyper_util::rt::TokioExecutor> {
    let mut builder =
        hyper_util::server::conn::auto::Builder::new(hyper_util::rt::TokioExecutor::new());
    builder
        .http1()
        .header_read_timeout(None)
        .max_headers(MAX_HEADERS)
        .max_buf_size(HEADER_WIRE_BYTES);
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
