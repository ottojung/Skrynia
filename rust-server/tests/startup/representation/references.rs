#[test]
fn reference_tables_preserve_null_and_identity() {
    let wat = r#"(module
      (type $unary (func (param i32) (result i32)))
      (table $funcs 4 funcref)
      (table $externs 2 externref)
      (global $g (mut funcref) (ref.null func))
      (elem (table $funcs) (i32.const 0) func $inc $dec)
      (func $inc (type $unary) (i32.add (local.get 0) (i32.const 1)))
      (func $dec (type $unary) (i32.sub (local.get 0) (i32.const 1)))
      (func (export "skrynia_main") (param i32 i32) (result i32)
        (if (i32.ne (call_indirect $funcs (type $unary) (i32.const 41) (i32.const 0)) (i32.const 42)) (then unreachable))
        (table.set $funcs (i32.const 0) (table.get $funcs (i32.const 1)))
        (if (i32.ne (call_indirect $funcs (type $unary) (i32.const 41) (i32.const 0)) (i32.const 40)) (then unreachable))
        (table.set $funcs (i32.const 2) (ref.null func))
        (if (i32.eqz (ref.is_null (table.get $funcs (i32.const 2)))) (then unreachable))
        (table.set $externs (i32.const 0) (ref.null extern))
        (if (i32.eqz (ref.is_null (table.get $externs (i32.const 0)))) (then unreachable))
        (table.set $funcs (i32.const 3) (ref.func $inc))
        (if (i32.ne (call_indirect $funcs (type $unary) (i32.const 1) (i32.const 3))
                    (i32.const 2)) (then unreachable))
        (global.set $g (ref.null func))
        (if (i32.eqz (ref.is_null (global.get $g))) (then unreachable))
        (global.set $g (ref.func $dec))
        (table.set $funcs (i32.const 3)
                    (select (result funcref)
                            (global.get $g)
                            (ref.null func)
                            (i32.const 1)))
        (if (i32.ne (call_indirect $funcs (type $unary) (i32.const 1) (i32.const 3)) (i32.const 0)) (then unreachable))
        (i32.const 0)))"#;
    let (dir, kernel) = super::rig("reference-tables", wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn null_reference_call_traps_instead_of_calling() {
    let wat = r#"(module
      (type $unary (func (param i32) (result i32)))
      (table $funcs 1 funcref)
      (func (export "skrynia_main") (param i32 i32) (result i32)
        (drop (call_indirect $funcs (type $unary) (i32.const 0) (i32.const 0)))
        (i32.const 0)))"#;
    let (dir, kernel) = super::rig("null-reference-call", wat);
    assert!(kernel.invoke(&[]).is_err());
    let _ = std::fs::remove_dir_all(dir);
}
