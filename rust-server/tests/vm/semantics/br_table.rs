#[test]
fn br_table_selects_a_multi_value_target() {
    let out = super::run(
        "br-table",
        "",
        r#"(i64.store (i32.const 128)
(i64.extend_i32_u
(i32.add
(block $b (result i32 i32)
(block $a (result i32 i32)
(br_table $a $b (i32.const 7) (i32.const 9) (i32.const 0)))
(i32.add)
(i32.const 100)))))"#,
    )
    .unwrap();
    assert_eq!(out, 116u64.to_le_bytes());
}
