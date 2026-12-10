#[test]
fn unrepresentable_response_header_names_fail_cleanly() {
    let response_headers: Vec<String> = (0..25_000).map(|i| format!("x-h-{i}: v")).collect();
    let discovery = super::super::provider::Discovery {
        status: 200,
        body: super::super::provider::DOUBLE.into(),
        response_headers,
        ..Default::default()
    };
    let provider = super::super::provider::start(discovery, 1);
    assert!(libskrynia::Syscalls::http(&provider.url).is_err());
    provider.join();
}
