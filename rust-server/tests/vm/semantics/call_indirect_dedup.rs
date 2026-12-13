const ITEMS: &str = r#"
(type $a (func (param i32) (result i32)))
(type $b (func (param i32) (result i32)))
(func $inc (param i32) (result i32) (i32.add (local.get 0) (i32.const 1)))
(elem (i32.const 0) func $inc)
"#;

#[test]
fn call_indirect_dedups_structurally_identical_types() {
    // $a and $b are separate type declarations with the same structure, so
    // the engine must canonicalize them to one function type for both the
    // table entry and each call_indirect check.
    let out = super::run(
        "call-indirect-dedup",
        ITEMS,
        r#"(i64.store (i32.const 128)
(i64.extend_i32_u
(i32.add
(call_indirect (type $a) (i32.const 10) (i32.const 0))
(call_indirect (type $b) (i32.const 20) (i32.const 0)))))"#,
    )
    .unwrap();
    assert_eq!(out, 32u64.to_le_bytes());
}
