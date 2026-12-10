use super::words;
use crate::eval::deep::{EVAL, WRITE};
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
  (drop (call $e (i64.const 4096)(i64.const {ilen})(i32.const 1)(i32.const 0)(i32.const 0)))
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
    assert_eq!(words(&r.kernel.invoke(&[]).unwrap()), (0, 2));
}
