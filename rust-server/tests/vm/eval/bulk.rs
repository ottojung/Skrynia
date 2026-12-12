use super::call::WRITE;
use super::rig::{rig, wat_data};

const CHILD_BULK: &str = r#"(module (import "skrynia_v3_3" "read" (func $r(param i32 i64 i64)(result i64))) (import "skrynia_v3_3" "write" (func $w(param i32 i64 i64)(result i64))) (memory(export "memory") 1) (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (if(i64.ne(call $r(local.get $in)(i64.const 0)(i64.const 2))(i64.const 2))(then(return(i32.const -7)))) (if(i64.ne(call $w(local.get $out)(i64.const 0)(i64.const 2))(i64.const 2))(then(return(i32.const -7)))) (i32.const 0)))"#;

#[test]
fn child_bulk_io_uses_private_memory_and_shared_cursor() {
    // Root puts "hi" in a RAM descriptor and passes it as the child's input.
    // The child bulk-reads both bytes into its private memory and bulk-writes
    // them to the output. The shared cursor is then at EOF, so the root seeks
    // back and reads 'h' again.
    let child = wat::parse_str(CHILD_BULK).unwrap();
    let root = format!(
        r#"(module (import "skrynia_v3_3" "eval" (func $e(param i64 i64 i32 i32)(result i64))) (import "skrynia_v3_3" "open_ram" (func $or(result i32))) (import "skrynia_v3_3" "read1" (func $r1(param i32)(result i32))) (import "skrynia_v3_3" "seek" (func $sk(param i32 i64)(result i64))) (import "skrynia_v3_3" "truncate" (func $tr(param i32 i64 i64)(result i32))) {WRITE} (memory(export "memory") 2) (data(i32.const 256) "hi") {data} (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (local $ram i32) (local.set $ram(call $or)) (drop(call $tr(local.get $ram)(i64.const 2) (i64.const 2))) (drop(call $w(local.get $ram)(i32.const 256)(i32.const 2))) (drop(call $sk(local.get $ram)(i64.const -2))) (if(i64.ne(call $e(i64.const 0)(i64.const {len})(local.get $ram)(local.get $out))(i64.const 0))(then unreachable)) (if(i64.ne(call $sk(local.get $ram)(i64.const -2))(i64.const 0))(then unreachable)) (drop(call $sk_write1_0(local.get $out)(call $r1(local.get $ram)))) (i32.const 0)))"#,
        len = child.len(),
        data = wat_data(0, &child),
    );
    let r = rig("bulk-child", &root);
    assert_eq!(r.kernel.invoke(&[]).unwrap(), b"hih");
}

#[test]
fn child_may_close_descriptor_and_parent_observes_same_table() {
    let child = wat::parse_str(
        r#"(module (import "skrynia_v3_3" "close" (func $c(param i32)(result i32))) (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)(call $c(local.get $in))))"#,
    )
    .unwrap();
    let root = format!(
        r#"(module (import "skrynia_v3_3" "eval" (func $e(param i64 i64 i32 i32)(result i64))) (import "skrynia_v3_3" "open_ram" (func $or(result i32))) (import "skrynia_v3_3" "read1" (func $r1(param i32)(result i32))) (import "skrynia_v3_3" "write1" (func $w1(param i32 i32)(result i32))) (memory(export "memory") 1) {data} (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (local $ram i32) (local.set $ram(call $or)) (if(i64.ne(call $e(i64.const 0)(i64.const {len})(local.get $ram)(local.get $out))(i64.const 0))(then unreachable)) (if(i32.ne(call $r1(local.get $ram))(i32.const -2))(then unreachable)) (drop(call $w1(local.get $out)(i32.const 88))) (i32.const 0)))"#,
        len = child.len(),
        data = wat_data(0, &child),
    );
    let r = rig("child-closes", &root);
    assert_eq!(r.kernel.invoke(&[]).unwrap(), b"X");
}
