use super::{dir, kernel};

#[test]
fn bulk_access_mode_errors_leave_scalar_cursors_usable() {
    let d = dir("bulk-mode");
    let root = r#"(module
      (import "skrynia_v3_1" "read" (func $rd (param i32 i64 i64) (result i64)))
      (import "skrynia_v3_1" "write" (func $wr (param i32 i64 i64) (result i64)))
      (import "skrynia_v3_1" "read1" (func $r1 (param i32) (result i32)))
      (import "skrynia_v3_1" "write1" (func $w1 (param i32 i32) (result i32)))
      (memory (export "memory") 1)
      (func (export "skrynia_main") (param $in i32)(param $out i32)(result i32)
        (if (i64.ne (call $rd (local.get $out) (i64.const 0) (i64.const 1)) (i64.const -4))
          (then unreachable))
        (if (i64.ne (call $wr (local.get $in) (i64.const 0) (i64.const 1)) (i64.const -4))
          (then unreachable))
        (drop (call $w1 (local.get $out) (call $r1 (local.get $in))))
        (i32.const 0)))"#;
    let k = kernel(&d, root);
    assert_eq!(
        k.invoke(b"y").unwrap(),
        b"y",
        "bulk mode errors do not move cursors"
    );
    let _ = std::fs::remove_dir_all(&d);
}
