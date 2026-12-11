use super::{EVAL, WRITE};
use crate::eval::rig::{rig, wat_data};

#[test]
fn root_callback_tail_calls_a_nested_eval() {
    let inner = wat::parse_str(r#"(module (import "app" "mark" (func $m)) (start $m))"#).unwrap();
    let outer = wat::parse_str(
        r#"(module (import "app" "f" (func $f (result i64)))
          (func (export "_start") (if (i64.ne (call $f) (i64.const 0)) (then unreachable))))"#,
    )
    .unwrap();
    let root = format!(
        r#"(module
{EVAL}
{WRITE}
(table(export "__indirect_function_table") 2 funcref)
(memory(export "memory") 2)
(global $hits (mut i64)(i64.const 0))
(func $cb (result i64)
  (return_call $e (i64.const 4096)(i64.const {ilen})(i32.const 1)(i32.const 0)(i32.const 0)))
(func $mark (global.set $hits (i64.add (global.get $hits)(i64.const 1))))
(elem(i32.const 0) func $cb $mark)
{outer_data}
{inner_data}
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
  (local $r i64)
  (local.set $r (call $e (i64.const 0)(i64.const {olen})(i32.const 0)(i32.const 0)(i32.const 0)))
  (i64.store (i32.const 128) (local.get $r))
  (i64.store (i32.const 136) (global.get $hits))
  (drop (call $w (local.get $out)(i32.const 128)(i32.const 16)))
  (i32.const 0)))"#,
        ilen = inner.len(),
        olen = outer.len(),
        inner_data = wat_data(4096, &inner),
        outer_data = wat_data(0, &outer),
    );
    let r = rig("tail-eval", &root);
    let out = r.kernel.invoke(&[]).unwrap();
    assert_eq!(i64::from_le_bytes(out[0..8].try_into().unwrap()), 0);
    assert_eq!(i64::from_le_bytes(out[8..16].try_into().unwrap()), 1);
}

#[test]
fn entry_tail_calls_imported_function() {
    let child = r#"(module
(import "app" "mark" (func $m))
(func (export "_start") (return_call $m)))"#;
    let supplied = "(func $cb (global.set $g(i64.const 1)))";
    assert_eq!(
        crate::eval::call::call("tail-entry", child, 0, 0, 0, supplied),
        (0, 1)
    );
}
