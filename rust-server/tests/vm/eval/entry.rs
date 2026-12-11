use super::call::{WRITE, call};
use super::rig::rig;

#[test]
fn missing_entrypoint_is_rejected() {
    assert_eq!(call("no-entry", "(module)", &[],).0, -3);
}

#[test]
fn wrong_entrypoint_type_is_rejected() {
    let child = "(module(func(export \"skrynia_main\")(param i32)(result i32)(i32.const 0)))";
    assert_eq!(call("bad-entry-type", child, &[],).0, -3);
    let child = "(module(func(export \"skrynia_main\")))";
    assert_eq!(call("bad-entry-void", child, &[],).0, -3);
}

#[test]
fn child_negative_status_passes_through() {
    let child = "(module(func(export \"skrynia_main\")(param i32 i32)(result i32)(i32.const -7)))";
    assert_eq!(call("neg-status", child, &[],).0, -7);
}

#[test]
fn child_positive_status_is_invalid() {
    let child = "(module(func(export \"skrynia_main\")(param i32 i32)(result i32)(i32.const 5)))";
    assert_eq!(call("pos-status", child, &[],).0, -3);
}

#[test]
fn explicit_descriptors_reach_child() {
    let child = r#"(module
(import "skrynia_v3_2" "read1" (func $r(param i32)(result i32)))
(import "skrynia_v3_2" "write1" (func $w(param i32 i32)(result i32)))
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
(drop(call $w(local.get $out)(call $r(local.get $in))))
(i32.const 0)))"#;
    assert_eq!(call("explicit-fds", child, b"Q"), (0, vec![b'Q']));
}

#[test]
fn code_outside_linear_memory_is_rejected() {
    let root = format!(
        r#"(module
(import "skrynia_v3_2" "eval" (func $e(param i64 i64 i32 i32)(result i64)))
{WRITE}
(memory(export "memory") 1)
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
(i64.store(i32.const 0)(call $e(i64.const 1099511627776)(i64.const 4)(local.get $in)(local.get $out)))
(drop(call $w(local.get $out)(i32.const 0)(i32.const 8)))
(i32.const 0)))"#
    );
    let r = rig("bounds", &root);
    let out = r.kernel.invoke(&[]).unwrap();
    assert_eq!(i64::from_le_bytes(out.try_into().unwrap()), -7);
}
