#[test]
fn core_wasm_features_preserve_execution_semantics() {
    let wat = r#"(module
      (type $pair (func (result i32 i64)))
      (memory $private (export "memory") 1)
      (memory $other 1)
      (table $functions i64 1 funcref)
      (global $value i32 (i32.add (i32.const 20) (i32.const 22)))
      (func $pair (type $pair) (global.get $value) (i64.const 19))
      (elem (table $functions) (i64.const 0) func $pair)
      (func (export "skrynia_main") (param i32 i32) (result i32)
        (local $a i32) (local $b i64)
        (call_indirect $functions (type $pair) (i64.const 0))
        (local.set $b)
        (local.set $a)
        (if (i64.ne (local.get $b) (i64.const 19)) (then unreachable))
        (i32.store $other (i32.const 0) (local.get $a))
        (memory.copy $private $other (i32.const 16) (i32.const 0) (i32.const 4))
        (if (i32.ne (i32.load $private (i32.const 16)) (i32.const 42)) (then unreachable))
        (if (i32.ne
          (i32x4.extract_lane 2 (i32x4.add
            (v128.const i32x4 1 2 3 4) (i32x4.splat (i32.const 6))))
          (i32.const 9)) (then unreachable))
        (if (i32.ne
          (i8x16.extract_lane_u 0
            (i8x16.relaxed_swizzle (i8x16.splat (i32.const 17)) (i8x16.splat (i32.const 3))))
          (i32.const 17)) (then unreachable))
        (i32.const 0)))"#;
    let (dir, kernel) = super::rig("core-features", wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
