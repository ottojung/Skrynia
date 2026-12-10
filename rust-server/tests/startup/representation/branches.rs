#[test]
fn branch_tables_select_and_copy_correct_targets() {
    let wat = r#"(module
      (func $plain (param $index i32) (result i32)
        (block $outer
          (block $middle
            (block $inner
              (br_table $inner $middle $outer (local.get $index)))
            (return (i32.const 11)))
          (return (i32.const 22)))
        (i32.const 33))
      (func $copy (param $index i32) (result i32 i64)
        (block $outer (result i32 i64)
          (i32.const 100)
          (block $middle (result i32 i64)
            (i64.const 200)
            (block $inner (result i32 i64)
              (i32.const 42) (i64.const 84)
              (br_table $inner $middle $outer (local.get $index)))
            (return))
          (return))
        (return))
      (func (export "skrynia_main") (param i32 i32) (result i32)
        (local $i i32) (local $a i32) (local $b i64)
        (if (i32.ne (call $plain (i32.const 0)) (i32.const 11)) (then unreachable))
        (if (i32.ne (call $plain (i32.const 1)) (i32.const 22)) (then unreachable))
        (if (i32.ne (call $plain (i32.const -1)) (i32.const 33)) (then unreachable))
        (loop $again
          (call $copy (local.get $i))
          (local.set $b) (local.set $a)
          (if (i32.ne (local.get $a) (i32.const 42)) (then unreachable))
          (if (i64.ne (local.get $b) (i64.const 84)) (then unreachable))
          (local.set $i (i32.add (local.get $i) (i32.const 1)))
          (br_if $again (i32.lt_u (local.get $i) (i32.const 4))))
        (i32.const 0)))"#;
    let (dir, kernel) = super::rig("branch-table-width", wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
