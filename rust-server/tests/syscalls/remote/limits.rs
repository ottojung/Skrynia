#[test]
fn response_headers_beyond_old_defaults_are_accepted() {
    let mut response_headers: Vec<String> = (0..25_000).map(|i| format!("x-a: {i}")).collect();
    response_headers.push(format!("x-large: {}", "x".repeat(1024 * 1024)));
    let discovery = super::super::provider::Discovery {
        status: 200,
        body: super::super::provider::DOUBLE.into(),
        response_headers,
        ..Default::default()
    };
    let provider = super::super::provider::start(discovery, 2);
    assert!(libskrynia::Syscalls::http(&provider.url).is_ok());
    provider.join();
}

#[test]
fn response_trailers_beyond_old_defaults_are_accepted() {
    let list = r#"[{"name":"double","params":["i32"],"results":["i32"]}]"#;
    let mut response_trailers: Vec<String> = (0..25_000).map(|i| format!("x-t: {i}")).collect();
    response_trailers.push(format!("x-large: {}", "x".repeat(64 * 1024)));
    let discovery = super::super::provider::Discovery {
        status: 200,
        body: format!(r#"{{"functions":{list}}}"#),
        version: Some(format!(
            r#"{{"version":"v","commit":"development","syscalls":{list}}}"#
        )),
        response_trailers: Some(response_trailers),
        ..Default::default()
    };
    let provider = super::super::provider::start(discovery, 2);
    assert!(libskrynia::Syscalls::http(&provider.url).is_ok());
    provider.join();
}

#[test]
fn ignored_response_chunk_extension_has_no_byte_budget() {
    let provider = super::super::provider::start(
        super::super::provider::Discovery {
            status: 200,
            body: super::super::provider::DOUBLE.into(),
            response_chunk_extension: Some(format!("ext={}", "x".repeat(32 * 1024))),
            response_trailers: Some(vec![]),
            ..Default::default()
        },
        2,
    );
    assert!(libskrynia::Syscalls::http(&provider.url).is_ok());
    provider.join();
}
