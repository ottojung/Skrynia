#[test]
fn response_header_names_beyond_old_map_capacity_are_accepted() {
    let response_headers: Vec<String> = (0..30_000).map(|i| format!("x-h-{i}: v")).collect();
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
