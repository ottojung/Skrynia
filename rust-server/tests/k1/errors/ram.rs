use super::{dir, kernel};

#[test]
fn unrepresentable_ram_size_is_range_error_without_mutation() {
    let d = dir("ram-range");
    let root = r#"(module
      (import "skrynia_v3_1" "open_ram" (func $ram (result i32)))
      (import "skrynia_v3_1" "truncate" (func $tr (param i32 i64) (result i32)))
      (import "skrynia_v3_1" "seek" (func $s (param i32 i64) (result i64)))
      (import "skrynia_v3_1" "write1" (func $w (param i32 i32) (result i32)))
      (import "skrynia_v3_1" "read1" (func $r (param i32) (result i32)))
      (func (export "skrynia_main") (param i32) (param $out i32) (result i32)
        (local $fd i32)
        (local.set $fd (call $ram))
        (if (i32.ne (call $tr (local.get $fd) (i64.const 4)) (i32.const 0))
          (then unreachable))
        (drop (call $w (local.get $fd) (i32.const 42)))
        (drop (call $w (local.get $out)
          (i32.and (call $tr (local.get $fd) (i64.const -1)) (i32.const 255))))
        (if (i64.ne (call $s (local.get $fd) (i64.const 0)) (i64.const 1))
          (then unreachable))
        (drop (call $s (local.get $fd) (i64.const -1)))
        (drop (call $w (local.get $out) (call $r (local.get $fd))))
        (i32.const 0)))"#;
    let k = kernel(&d, root);
    let out = k.invoke(b"").unwrap();
    assert_eq!(k.ram().len(), 4);
    assert_eq!(out, vec![250, 42]);
    let _ = std::fs::remove_dir_all(&d);
}
