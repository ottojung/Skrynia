mod version;
use axum::{Router, routing::any};
use std::sync::Arc;
#[derive(Clone)]
pub struct App {
    pub kernel: Arc<crate::boot::Kernel>,
}
pub fn router(kernel: crate::boot::Kernel) -> Router {
    Router::new()
        .route("/version", any(version::handle))
        .fallback(any(super::handle::handle))
        .with_state(App {
            kernel: Arc::new(kernel),
        })
}
