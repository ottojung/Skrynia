use super::{Common, preflight_fixture, run};
use axum::{
    body::{Body, Bytes},
    http::{Request, StatusCode},
};
use futures_util::stream;
use std::io;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tokio::sync::mpsc;
use tokio::time::Duration;

#[tokio::test(start_paused = true)]
async fn preflight_observes_earlier_total_deadline() {
    for (request_total, response_total) in [(1, 100), (100, 1)] {
        let (out_tx, out_rx) = mpsc::channel(4);
        let calls = Arc::new(AtomicUsize::new(0));
        let common = Common {
            kernel: preflight_fixture::kernel(calls.clone()),
            lim: super::super::pump::Limits {
                max: 1024,
                inactivity: Duration::from_secs(5),
                total: Duration::from_secs(request_total),
            },
            t: super::super::term::new(),
            out_tx,
            out_rx,
            deadline: tokio::time::Instant::now() + Duration::from_secs(response_total),
            terminal: {
                let (tx, _rx) = mpsc::channel(4);
                tx.clone().try_reserve_owned().unwrap()
            },
        };
        let parts = stream::pending::<Result<Bytes, io::Error>>();
        let request = Request::post("/").body(Body::from_stream(parts)).unwrap();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let permit = permits.clone().try_acquire_owned().unwrap();
        let start = tokio::time::Instant::now();
        let res = tokio::time::timeout(Duration::from_secs(2), run(common, request, permit))
            .await
            .expect("preflight must stop at the earlier total deadline");
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
        assert!((Duration::from_secs(1)..=Duration::from_millis(1001)).contains(&start.elapsed()));
        assert_eq!(permits.available_permits(), 1);
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }
}
