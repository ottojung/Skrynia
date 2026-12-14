use crate::eval::rig::{rig, wat_data};

#[test]
fn nested_eval_error_restores_each_descriptor_table() {
    // The grandchild opens RAM (descriptor 2), writes 'x' and traps. Both
    // eval frames must return the same table: the root's next descriptor is
    // 3 and descriptor 2 still holds 'x' at cursor 1.
    let grandchild = wat::parse_str(
        r#"(module (import "skrynia_v3_3" "open_ram" (func $or(result i32))) (import "skrynia_v3_3" "write1" (func $w1(param i32 i32)(result i32))) (import "skrynia_v3_3" "truncate" (func $tr(param i32 i64 i64)(result i32))) (memory(export "memory") 1) (func(export "skrynia_main")(param i32 i32)(result i32) (local $fd i32) (local.set $fd(call $or)) (drop(call $tr(local.get $fd)(i64.const 1)(i64.const 1))) (drop(call $w1(local.get $fd)(i32.const 120))) unreachable))"#,
    )
    .unwrap();
    let child = wat::parse_str(format!(
        r#"(module (import "skrynia_v3_3" "eval" (func $e(param i64 i64 i32 i32)(result i64))) (memory(export "memory") 1) {data} (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (i32.wrap_i64(call $e(i64.const 0)(i64.const {len})(local.get $in)(local.get $out)))))"#,
        len = grandchild.len(),
        data = wat_data(0, &grandchild),
    ))
    .unwrap();
    let root = format!(
        r#"(module (import "skrynia_v3_3" "eval" (func $e(param i64 i64 i32 i32)(result i64))) (import "skrynia_v3_3" "open_ram" (func $or(result i32))) (import "skrynia_v3_3" "read1" (func $r1(param i32)(result i32))) (import "skrynia_v3_3" "seek" (func $sk(param i32 i64)(result i64))) (import "skrynia_v3_3" "write1" (func $w1(param i32 i32)(result i32))) (memory(export "memory") 1) {data} (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (if(i32.ne(i32.wrap_i64(call $e(i64.const 0)(i64.const {len})(local.get $in)(local.get $out)))(i32.const -5))(then unreachable)) (if(i32.ne(call $or)(i32.const 3))(then unreachable)) (if(i64.ne(call $sk(i32.const 2)(i64.const -1))(i64.const 0))(then unreachable)) (if(i32.ne(call $r1(i32.const 2))(i32.const 120))(then unreachable)) (drop(call $w1(local.get $out)(i32.const 75))) (i32.const 0)))"#,
        len = child.len(),
        data = wat_data(0, &child),
    );
    let r = rig("nested-error", &root);
    assert_eq!(r.kernel.invoke(&[]).unwrap(), b"K");
}
