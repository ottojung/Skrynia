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

#[test]
fn br_table_copies_multi_value_to_each_selected_depth() {
    let out = super::run(
        "br-table-depths",
        r#"(func $pick (param $i i32) (result i32)
(block $outer (result i32 i32)
(block $middle (result i32 i32)
(block $inner (result i32 i32)
(i32.const 1) (i32.const 2)
(br_table $inner $middle $outer (local.get $i)))
(i32.add (i32.const 10)))
(i32.add (i32.const 100)))
(i32.add))"#,
        r#"(i64.store (i32.const 128)
(i64.extend_i32_u
(i32.add
(i32.mul (call $pick (i32.const 0)) (i32.const 10000))
(i32.add
(i32.mul (call $pick (i32.const 1)) (i32.const 100))
(call $pick (i32.const 9))))))"#,
    )
    .unwrap();
    assert_eq!(out, 1140303u64.to_le_bytes());
}
