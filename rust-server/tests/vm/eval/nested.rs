use super::call::WRITE;
use super::rig::{rig, wat_data};

#[test]
fn nested_eval_is_identical_and_shares_descriptor_table() {
    // Inner: bulk-writes "I" plus its freshly opened RAM descriptor number
    // (3: root input 0, output 1, outer's RAM 2) to the output, returns -4.
    let inner = wat::parse_str(
        r#"(module (import "skrynia_v3_2" "open_ram" (func $or(result i32))) (import "skrynia_v3_2" "write" (func $wr(param i32 i64 i64)(result i64))) (import "skrynia_v3_2" "write1" (func $w1(param i32 i32)(result i32))) (memory(export "memory") 1) (data(i32.const 0) "I") (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (drop(call $wr(local.get $out)(i64.const 0)(i64.const 1))) (drop(call $w1(local.get $out)(call $or))) (i32.const -4)))"#,
    )
    .unwrap();
    // Outer: opens a RAM descriptor, writes "O", nested-evals the inner
    // program from its own private memory with the same descriptors, and
    // propagates the inner status unchanged.
    let outer = wat::parse_str(format!(
        r#"(module (import "skrynia_v3_2" "eval" (func $e(param i64 i64 i32 i32)(result i64))) (import "skrynia_v3_2" "open_ram" (func $or(result i32))) (import "skrynia_v3_2" "write1" (func $w1(param i32 i32)(result i32))) (memory(export "memory") 2) {inner_data} (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (local $r i64) (drop(call $or)) (drop(call $w1(local.get $out)(i32.const 79))) (local.set $r(call $e(i64.const 8192)(i64.const {ilen})(local.get $in)(local.get $out))) (i32.wrap_i64(local.get $r))))"#,
        ilen = inner.len(),
        inner_data = wat_data(8192, &inner),
    ))
    .unwrap();
    let root = format!(
        r#"(module (import "skrynia_v3_2" "eval" (func $e(param i64 i64 i32 i32)(result i64))) {WRITE} (memory(export "memory") 1) {outer_data} (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (local $r i64) (local.set $r(call $e(i64.const 0)(i64.const {olen})(local.get $in)(local.get $out))) (i64.store(i32.const 128)(local.get $r)) (drop(call $w(local.get $out)(i32.const 128)(i32.const 8))) (i32.const 0)))"#,
        olen = outer.len(),
        outer_data = wat_data(0, &outer),
    );
    let r = rig("nested-direct", &root);
    let out = r.kernel.invoke(&[]).unwrap();
    let (body, status) = out.split_at(out.len() - 8);
    assert_eq!(
        body, b"OI\x03",
        "nested child writes and descriptor numbering"
    );
    assert_eq!(i64::from_le_bytes(status.try_into().unwrap()), -4);
}
