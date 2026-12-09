use tokio::sync::oneshot;
use tokio_util::task::TaskTracker;

pub(super) fn spawn(
    workers: &TaskTracker,
    execute: impl FnOnce() -> Result<(), i32> + Send + 'static,
) -> oneshot::Receiver<Result<(), i32>> {
    let (complete, result) = oneshot::channel();
    let token = workers.token();
    let runtime = tokio::runtime::Handle::current();
    // A native thread is allocated by the host for each invocation.
    // No fixed executor pool can queue a program behind other programs.
    // The stack is explicitly the allocation the engine guard is derived
    // from (boot/engine.rs); never fall back to the platform default.
    // If thread creation fails, dropping the closure closes the result channel.
    let builder = std::thread::Builder::new().stack_size(crate::boot::engine::WORKER_STACK_SIZE);
    let _ = builder.spawn(move || {
        let _token = token;
        let _runtime = runtime.enter();
        let _ = complete.send(execute());
    });
    result
}

#[cfg(test)]
mod tests;
