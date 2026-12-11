#[test]
fn memories_are_addressed_independently() {
    let out = super::run(
        "multi-memory",
        "(memory 1)",
        r#"(i32.store 1 (i32.const 0) (i32.const 77))
(i64.store (i32.const 128)
(i64.extend_i32_u (i32.load 1 (i32.const 0))))"#,
    )
    .unwrap();
    assert_eq!(out, 77u64.to_le_bytes());
}
