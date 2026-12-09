use super::fixture;
use axum::{
    body::{Body, Bytes},
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use tokio::time::{Duration, timeout};
use tower::ServiceExt;

#[tokio::test]
async fn concurrent_requests_are_accepted_without_an_admission_limit() {
    let app = fixture::app();
    let mut senders = Vec::new();
    let mut responses = Vec::new();
    for _ in 0..17 {
        let (tx, req) = fixture::input();
        let response = timeout(Duration::from_secs(2), app.clone().oneshot(req))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        senders.push(tx);
        responses.push(response);
    }
    for tx in senders {
        tx.send(Bytes::from_static(b"x")).await.unwrap();
    }
    for response in responses {
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(body, b"AB"[..]);
    }
    let accepted = timeout(
        Duration::from_secs(2),
        app.oneshot(Request::post("/").body(Body::empty()).unwrap()),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(accepted.status(), StatusCode::OK);
}
