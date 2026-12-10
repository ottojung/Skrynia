#[test]
fn duplicate_module_type_indices_dedup_to_one_call_indirect_signature() {
    let wat = r#"(module
      (type $by_i32 (func (param i32) (result i32)))
      (type $by_i64 (func (param i64) (result i64)))
      (type $by_i32_again (func (param i32) (result i32)))
      (table 4 funcref)
      (elem (i32.const 0) $inc $neg $double $wide)
      (func $inc (type $by_i32) (i32.add (local.get 0) (i32.const 1)))
      (func $neg (type $by_i32_again) (i32.sub (i32.const 0) (local.get 0)))
      (func $double (type $by_i32) (i32.mul (local.get 0) (i32.const 2)))
      (func $wide (type $by_i64) (i64.mul (local.get 0) (i64.const 2)))
      (func (export "skrynia_main") (param i32 i32) (result i32)
        (if (i32.ne (call_indirect (type $by_i32_again) (i32.const 41) (i32.const 0))
                    (i32.const 42)) (then unreachable))
        (if (i32.ne (call_indirect (type $by_i32) (i32.const 7) (i32.const 2))
                    (i32.const 14)) (then unreachable))
        (if (i64.ne (call_indirect (type $by_i64) (i64.const 9) (i32.const 3))
                    (i64.const 18)) (then unreachable))
        (i32.const 0)))"#;
    let (dir, kernel) = super::rig("dedup-handles", wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn call_indirect_signature_mismatch_still_traps() {
    let wat = r#"(module
      (type $by_i32 (func (param i32) (result i32)))
      (type $by_i64 (func (param i64) (result i64)))
      (table 1 funcref)
      (elem (i32.const 0) $wide)
      (func $wide (type $by_i64) (i64.mul (local.get 0) (i64.const 2)))
      (func (export "skrynia_main") (param i32 i32) (result i32)
        (drop (call_indirect (type $by_i32) (i32.const 1) (i32.const 0)))
        (i32.const 0)))"#;
    let (dir, kernel) = super::rig("bad-signature", wat);
    assert!(kernel.invoke(&[]).is_err());
    let _ = std::fs::remove_dir_all(dir);
}
