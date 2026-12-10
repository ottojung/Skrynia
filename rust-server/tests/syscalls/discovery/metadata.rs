#[test]
fn ignored_discovery_and_version_metadata_has_no_depth_budget() {
    let nested = format!("{}null{}", r#"[{"x":"#.repeat(20_000), "}]".repeat(20_000));
    let list =
        format!(r#"[{{"name":"double","params":["i32"],"results":["i32"],"extra":{nested}}}]"#);
    let provider = super::super::provider::start(
        super::super::provider::Discovery {
            status: 200,
            body: format!(r#"{{"extra":{nested},"functions":{list}}}"#),
            version: Some(format!(r#"{{"extra":{nested},"syscalls":{list}}}"#)),
            ..Default::default()
        },
        2,
    );
    assert!(libskrynia::Syscalls::http(&provider.url).is_ok());
    provider.join();
}
