use super::spawn;
use std::time::Duration;
use tokio_util::task::TaskTracker;

#[tokio::test]
async fn shutdown_waits_for_execution_even_when_result_is_dropped() {
    let workers = TaskTracker::new();
    let (release, blocked) = std::sync::mpsc::channel();
    let result = spawn(&workers, move || {
        blocked.recv().unwrap();
        Ok(())
    });
    drop(result);
    workers.close();
    assert!(
        tokio::time::timeout(Duration::from_millis(10), workers.wait())
            .await
            .is_err()
    );
    release.send(()).unwrap();
    tokio::time::timeout(Duration::from_secs(2), workers.wait())
        .await
        .unwrap();
}
