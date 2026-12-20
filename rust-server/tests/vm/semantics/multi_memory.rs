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

#[test]
fn memory_copy_spans_distinct_memories() {
    let out = super::run(
        "multi-memory-copy",
        "(memory 1)",
        r#"(i32.store 1 (i32.const 0) (i32.const 305419896))
(memory.copy 0 1 (i32.const 16) (i32.const 0) (i32.const 4))
(i64.store (i32.const 128)
(i64.extend_i32_u (i32.load (i32.const 16))))"#,
    )
    .unwrap();
    assert_eq!(out, 305419896u64.to_le_bytes());
}
