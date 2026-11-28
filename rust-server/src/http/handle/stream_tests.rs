use super::{super::Common, kernel_fixture, run as stream_run};
use axum::{
    body::{Body, Bytes},
    http::{Request, StatusCode},
};
use futures_util::stream::unfold;
use std::{io, sync::Arc, time::Duration};
use tokio::{
    sync::{Semaphore, mpsc},
    time::{Instant, timeout},
};

const WAIT_ROOT: &str = include_str!("../../../test-fixtures/wait_then_eof.wat");

#[tokio::test]
async fn response_deadline_does_not_release_a_live_worker_permit() {
    let fixture = kernel_fixture::kernel(&wat::parse_str(WAIT_ROOT).unwrap());
    let permits = Arc::new(Semaphore::new(1));
    let permit = permits.clone().try_acquire_owned().unwrap();
    let (body_tx, body_rx) = mpsc::unbounded_channel::<io::Result<Bytes>>();
    let body = unfold(
        body_rx,
        |mut r| async move { r.recv().await.map(|v| (v, r)) },
    );
    let (out_tx, out_rx) = mpsc::channel(4);
    let terminal = out_tx.clone().try_reserve_owned().unwrap();
    let common = Common {
        kernel: fixture.kernel,
        lim: super::super::pump::Limits {
            max: 1024,
            inactivity: Duration::from_secs(10),
            total: Duration::from_secs(10),
        },
        t: super::super::term::new(),
        out_tx,
        out_rx,
        deadline: Instant::now() + Duration::from_millis(50),
        terminal,
    };
    let request = Request::post("/").body(Body::from_stream(body)).unwrap();
    let response = timeout(Duration::from_secs(1), stream_run(common, request, permit))
        .await
        .expect("HTTP wait must stop at response deadline");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(permits.available_permits(), 0, "live worker holds permit");

    body_tx.send(Ok(Bytes::from_static(b"x"))).unwrap();
    drop(body_tx);
    kernel_fixture::wait_released(&permits).await;
}
