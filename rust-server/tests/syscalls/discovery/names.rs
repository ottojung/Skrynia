#[test]
fn accepts_url_representable_names_and_multiple_discovery_entries() {
    let long = "x".repeat(129);
    let mut functions: Vec<String> = (0..257)
        .map(|i| format!(r#"{{"name":"f{i}","params":[],"results":[]}}"#))
        .collect();
    functions.push(format!(
        r#"{{"name":"a b/c?d#{long}","params":[],"results":[]}}"#
    ));
    let body = format!(
        "{}{{\"functions\":[{}]}}",
        " ".repeat(1024 * 1024),
        functions.join(",")
    );
    let discovery = super::super::provider::Discovery {
        status: 200,
        body,
        ..Default::default()
    };
    let provider = super::super::provider::start(discovery, 2);
    assert!(libskrynia::Syscalls::http(&provider.url).is_ok());
    provider.join();
}
