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
    // If thread creation fails, dropping the closure closes the result channel.
    let _ = std::thread::Builder::new().spawn(move || {
        let _token = token;
        let _runtime = runtime.enter();
        let _ = complete.send(execute());
    });
    result
}

#[cfg(test)]
mod tests;
