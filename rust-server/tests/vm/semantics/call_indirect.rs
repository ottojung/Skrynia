const ITEMS: &str = r#"
(type $t (func (param i32) (result i32)))
(func $inc (param i32) (result i32) (i32.add (local.get 0) (i32.const 1)))
(func $double (param i32) (result i32) (i32.mul (local.get 0) (i32.const 2)))
(elem (i32.const 0) func $inc $double)
"#;

#[test]
fn call_indirect_uses_shared_function_types() {
    let out = super::run(
        "call-indirect",
        ITEMS,
        r#"(i64.store (i32.const 128)
(i64.extend_i32_u
(i32.add
(call_indirect (type $t) (i32.const 10) (i32.const 0))
(call_indirect (type $t) (i32.const 20) (i32.const 1)))))"#,
    )
    .unwrap();
    assert_eq!(out, 51u64.to_le_bytes());
}

#[test]
fn call_indirect_type_mismatch_traps() {
    let items = r#"
(type $t (func (param i32) (result i32)))
(func $wide (param i64) (result i64) (local.get 0))
(elem (i32.const 0) func $wide)
"#;
    let result = super::run(
        "call-indirect-mismatch",
        items,
        r#"(i64.store (i32.const 128)
(i64.extend_i32_u (call_indirect (type $t) (i32.const 1) (i32.const 0))))"#,
    );
    assert!(result.is_err());
}
