use super::{dir, kernel};

#[test]
fn unsupported_live_descriptor_operations_are_not_bad_handles() {
    let d = dir("descriptor-kinds");
    let root = r#"(module
      (import "skrynia_v3_3" "open_ram" (func $ram (result i32)))
      (import "skrynia_v3_3" "open_disk" (func $disk (param i64 i64 i32) (result i32)))
      (import "skrynia_v3_3" "open_directory" (func $dir (param i64 i64) (result i32)))
      (import "skrynia_v3_3" "next_entry" (func $next (param i32 i64 i64) (result i32)))
      (import "skrynia_v3_3" "truncate" (func $tr (param i32 i64 i64) (result i32)))
      (import "skrynia_v3_3" "close" (func $close (param i32) (result i32)))
      (import "skrynia_v3_3" "read1" (func $read (param i32) (result i32)))
      (import "skrynia_v3_3" "write1" (func $write (param i32 i32) (result i32)))
      (memory (export "memory") 1)
      (data (i32.const 0) "user/.user/x")
      (func $eq (param $actual i32) (param $expected i32)
        (if (i32.ne (local.get $actual) (local.get $expected)) (then unreachable)))
      (func $wrong (param $fd i32)
        (call $eq (call $next (local.get $fd) (i64.const 16) (i64.const 1)) (i32.const -4)))
      (func (export "skrynia_main") (param $in i32) (param $out i32) (result i32)
        (local $r i32) (local $d i32) (local $f i32)
        (local.set $r (call $ram))
        (local.set $d (call $dir (i64.const 0) (i64.const 6)))
        (local.set $f (call $disk (i64.const 6) (i64.const 6) (i32.const 7)))
        (i32.store8 (i32.const 16) (i32.const 165))
        (call $wrong (local.get $in))
        (call $wrong (local.get $out))
        (call $wrong (local.get $r))
        (call $wrong (local.get $f))
        (call $eq (call $tr (local.get $d) (i64.const 0) (i64.const 0)) (i32.const -4))
        (call $eq (call $close (local.get $d)) (i32.const 0))
        (call $eq (call $next (local.get $d) (i64.const 16) (i64.const 1)) (i32.const -2))
        (call $eq (call $tr (local.get $d) (i64.const 0) (i64.const 0)) (i32.const -2))
        (call $eq (call $next (local.get $in) (i64.const 65536) (i64.const 1)) (i32.const -7))
        (call $eq (i32.load8_u (i32.const 16)) (i32.const 165))
        (call $eq (call $write (local.get $out) (call $read (local.get $in))) (i32.const 0))
        (i32.const 0)))"#;
    let k = kernel(&d, root);
    assert_eq!(k.invoke(b"x").unwrap(), b"x");
    let _ = std::fs::remove_dir_all(&d);
}
