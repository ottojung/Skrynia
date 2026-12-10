mod version;
use axum::{Router, routing::any};
use std::sync::Arc;
use tokio_util::task::TaskTracker;
#[derive(Clone)]
pub struct App {
    pub kernel: Arc<crate::boot::Kernel>,
    pub workers: TaskTracker,
}
pub fn router(kernel: crate::boot::Kernel) -> Router {
    router_with_tracker(kernel, TaskTracker::new())
}

pub(crate) fn router_with_tracker(kernel: crate::boot::Kernel, workers: TaskTracker) -> Router {
    Router::new()
        .route("/version", any(version::handle))
        .fallback(any(super::handle::handle))
        .with_state(App {
            kernel: Arc::new(kernel),
            workers,
        })
}
