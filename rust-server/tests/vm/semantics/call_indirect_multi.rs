const ITEMS: &str = r#"
(type $pair (func (result i32 i64)))
(func $pair (type $pair) (i32.const 42) (i64.const 19))
(elem (i32.const 0) func $pair)
(func $packed (result i64)
  (local $a i32) (local $b i64)
  (call_indirect (type $pair) (i32.const 0))
  (local.set $b)
  (local.set $a)
  (i64.or
    (i64.shl (i64.extend_i32_u (local.get $a)) (i64.const 32))
    (i64.extend_i32_u (i32.wrap_i64 (local.get $b)))))
"#;

#[test]
fn call_indirect_delivers_multiple_results_in_order() {
    let out = super::run(
        "call-indirect-multi",
        ITEMS,
        r#"(i64.store (i32.const 128) (call $packed))"#,
    )
    .unwrap();
    assert_eq!(out, 180388626451u64.to_le_bytes());
}
