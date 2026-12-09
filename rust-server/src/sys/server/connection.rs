use futures_util::FutureExt as _;
use tower::ServiceExt as _;

pub(super) async fn serve(
    io: tokio::net::TcpStream,
    router: axum::Router,
    signal: tokio::sync::watch::Sender<()>,
) {
    let io = hyper_util::rt::TokioIo::new(io);
    let tower = router.map_request(|request: hyper::Request<hyper::body::Incoming>| {
        request.map(axum::body::Body::new)
    });
    let service = hyper_util::service::TowerToHyperService::new(tower);
    let builder = super::transport::builder();
    let mut connection = Box::pin(builder.serve_connection(io, service).with_upgrades());
    let mut closed = Box::pin(signal.closed().fuse());
    loop {
        tokio::select! {
            result = connection.as_mut() => {
                let _ = result;
                break;
            }
            _ = closed.as_mut() => connection.as_mut().graceful_shutdown(),
        }
    }
}
