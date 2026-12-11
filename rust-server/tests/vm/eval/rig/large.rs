use super::{rig, rig_bytes};

// Append a valid custom section, including its empty name. Its contents
// have no execution semantics, so module size alone cannot change behavior.
fn with_custom_section(mut bytes: Vec<u8>) -> Vec<u8> {
    let size = 9 * 1024 * 1024;
    bytes.push(0);
    let mut n = size;
    while n >= 128 {
        bytes.push((n as u8 & 127) | 128);
        n >>= 7;
    }
    bytes.push(n as u8);
    bytes.resize(bytes.len() + size, 0);
    bytes
}

#[test]
fn large_valid_root_and_evaluated_modules_execute() {
    let root = wat::parse_str(
        r#"(module (func (export "skrynia_main") (param i32 i32) (result i32) (i32.const 0)))"#,
    )
    .unwrap();
    let large_root = rig_bytes("large-root", &with_custom_section(root));
    assert!(large_root.kernel.invoke(&[]).unwrap().is_empty());

    let child = with_custom_section(
        wat::parse_str(
            "(module (func (export \"skrynia_main\")(param i32 i32)(result i32)(i32.const 0)))",
        )
        .unwrap(),
    );
    let root = r#"(module
      (import "skrynia_v3_2" "read" (func $r (param i32 i64 i64) (result i64)))
      (import "skrynia_v3_2" "eval" (func $e (param i64 i64 i32 i32) (result i64)))
      (memory (export "memory") 160)
      (func (export "skrynia_main") (param $in i32) (param i32) (result i32)
        (local $pos i64) (local $n i64)
        (loop $read
          (local.set $n (call $r (local.get $in) (local.get $pos) (i64.sub (i64.const 10485760) (local.get $pos))))
          (if (i64.lt_s (local.get $n) (i64.const 0)) (then (return (i32.wrap_i64 (local.get $n)))))
          (local.set $pos (i64.add (local.get $pos) (local.get $n)))
          (br_if $read (i64.gt_s (local.get $n) (i64.const 0))))
        (i32.wrap_i64 (call $e (i64.const 0) (local.get $pos) (local.get $in) (local.get 1)))))"#;
    let evaluator = rig("large-eval", root);
    assert!(evaluator.kernel.invoke(&child).unwrap().is_empty());
}
