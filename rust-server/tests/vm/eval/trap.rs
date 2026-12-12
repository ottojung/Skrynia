use super::call::{WRITE, call};
use super::rig::{rig, wat_data};

#[test]
fn start_section_trap_is_io_error() {
    let child = "(module(func $init(unreachable))(start $init)(func(export \"skrynia_main\")(param i32 i32)(result i32)(i32.const 0)))";
    assert_eq!(call("start-trap", child, &[],).0, -5);
}

#[test]
fn child_trap_returns_error_and_parent_recovers() {
    let bad = wat::parse_str(
        "(module(func(export \"skrynia_main\")(param i32 i32)(result i32)unreachable))",
    )
    .unwrap();
    let good = wat::parse_str(
        "(module(func(export \"skrynia_main\")(param i32 i32)(result i32)(i32.const 0)))",
    )
    .unwrap();
    let root = format!(
        r#"(module (import "skrynia_v3_3" "eval" (func $e(param i64 i64 i32 i32)(result i64))) {WRITE} (memory(export "memory") 2) {db} {dg} (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (local $a i64)(local $b i64) (local.set $a(call $e(i64.const 0)(i64.const {bl})(local.get $in)(local.get $out))) (local.set $b(call $e(i64.const 8192)(i64.const {gl})(local.get $in)(local.get $out))) (i64.store(i32.const 128)(local.get $a)) (i64.store(i32.const 136)(local.get $b)) (drop(call $w(local.get $out)(i32.const 128)(i32.const 16))) (i32.const 0)))"#,
        db = wat_data(0, &bad),
        dg = wat_data(8192, &good),
        bl = bad.len(),
        gl = good.len(),
    );
    let r = rig("trap-recovery", &root);
    let out = r.kernel.invoke(&[]).unwrap();
    assert_eq!(i64::from_le_bytes(out[0..8].try_into().unwrap()), -5);
    assert_eq!(i64::from_le_bytes(out[8..16].try_into().unwrap()), 0);
}

#[test]
fn trap_restores_descriptor_table_with_continuity() {
    // The child opens RAM (descriptor 2), writes 'x', then traps. The root
    // must still own descriptor 2 with its cursor advanced, and the next
    // descriptor issued must be 3, proving the table was restored intact.
    let bad = wat::parse_str(
        r#"(module (import "skrynia_v3_3" "open_ram" (func $or(result i32))) (import "skrynia_v3_3" "write1" (func $w1(param i32 i32)(result i32))) (import "skrynia_v3_3" "truncate" (func $tr(param i32 i64 i64)(result i32))) (func(export "skrynia_main")(param i32 i32)(result i32)(local $fd i32) (local.set $fd(call $or)) (drop(call $tr(local.get $fd)(i64.const 1) (i64.const 1))) (drop(call $w1(local.get $fd)(i32.const 120))) unreachable))"#,
    )
    .unwrap();
    let root = format!(
        r#"(module (import "skrynia_v3_3" "eval" (func $e(param i64 i64 i32 i32)(result i64))) (import "skrynia_v3_3" "open_ram" (func $or(result i32))) (import "skrynia_v3_3" "read1" (func $r1(param i32)(result i32))) (import "skrynia_v3_3" "seek" (func $sk(param i32 i64)(result i64))) (import "skrynia_v3_3" "write1" (func $w1(param i32 i32)(result i32))) (memory(export "memory") 1) {data} (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (if(i64.ne(call $e(i64.const 0)(i64.const {len})(local.get $in)(local.get $out))(i64.const -5))(then unreachable)) (if(i32.ne(call $or)(i32.const 3))(then unreachable)) (if(i64.ne(call $sk(i32.const 2)(i64.const -1))(i64.const 0))(then unreachable)) (if(i32.ne(call $r1(i32.const 2))(i32.const 120))(then unreachable)) (drop(call $w1(local.get $out)(i32.const 75))) (i32.const 0)))"#,
        len = bad.len(),
        data = wat_data(0, &bad),
    );
    let r = rig("trap-table", &root);
    assert_eq!(r.kernel.invoke(&[]).unwrap(), b"K");
}
