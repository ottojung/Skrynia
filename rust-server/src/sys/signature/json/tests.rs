#[test]
fn malformed_json_and_required_field_types_are_rejected() {
    for value in [
        r#"{"functions":[],"extra":[{"x":1,}]}"#,
        r#"{"functions":[],"extra":[1 2]}"#,
        r#"{"functions":[{"name":3,"params":[],"results":[]}]}"#,
        r#"{"functions":[{"name":"x","params":[1],"results":[]}]}"#,
        r#"{"functions":[{"name":"x","params":[],"results":"i32"}]}"#,
        r#"{"functions":[{"name":"x","params":[]}]}"#,
    ] {
        assert!(super::from_discovery(value.as_bytes()).is_err(), "{value}");
    }
}

#[test]
fn duplicate_json_keys_keep_existing_last_value_semantics() {
    let value = br#"{"functions":null,"functions":[{"name":null,"name":"x","params":[],"results":["i32"]}]}"#;
    let signatures = super::from_discovery(value).unwrap();
    assert_eq!(signatures["x"].results(), "i");
}

#[test]
fn duplicate_syscall_names_remain_invalid() {
    let value = br#"{"functions":[{"name":"x","params":[],"results":[]},{"name":"x","params":[],"results":[]}]}"#;
    assert!(super::from_discovery(value).is_err());
}
