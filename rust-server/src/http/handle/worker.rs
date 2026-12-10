use tokio::task::JoinHandle;
use tokio_util::task::TaskTracker;

pub(super) fn spawn(
    workers: &TaskTracker,
    execute: impl FnOnce() -> Result<(), i32> + Send + 'static,
) -> JoinHandle<Result<(), i32>> {
    workers.spawn_blocking(execute)
}

#[cfg(test)]
mod tests;
