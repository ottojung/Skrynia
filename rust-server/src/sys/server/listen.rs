use super::shutdown;

pub(super) async fn serve(kernel: crate::boot::Kernel) -> Result<(), Box<dyn std::error::Error>> {
    let addr = std::env::var("SKRYNIA_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    let workers = tokio_util::task::TaskTracker::new();
    let result = axum::serve(
        listener,
        crate::http::router_with_tracker(kernel, workers.clone()),
    )
    .with_graceful_shutdown(shutdown::shutdown())
    .await;
    workers.close();
    workers.wait().await;
    result?;
    Ok(())
}
