use super::words;
use crate::eval::deep::{EVAL, WRITE};
use crate::eval::rig::{rig, wat_data};

#[test]
fn child_start_section_callback_resumes_through_the_driver() {
    let child = wat::parse_str(
        r#"(module
          (import "app" "f" (func $f))
          (func $init (call $f))
          (start $init))"#,
    )
    .unwrap();
    let root = format!(
        r#"(module
{EVAL}
{WRITE}
(table(export "__indirect_function_table") 1 funcref)
(memory(export "memory") 2)
(global $hits (mut i64)(i64.const 0))
(func $cb (global.set $hits (i64.add (global.get $hits)(i64.const 1))))
(elem(i32.const 0) func $cb)
{data}
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
  (local $r i64)
  (local.set $r (call $e (i64.const 0)(i64.const {len})(i32.const 0)(i32.const 0)(i32.const 0)))
  (i64.store (i32.const 128) (local.get $r))
  (i64.store (i32.const 136) (global.get $hits))
  (drop (call $w (local.get $out)(i32.const 128)(i32.const 16)))
  (i32.const 0)))"#,
        len = child.len(),
        data = wat_data(0, &child),
    );
    let r = rig("start-child", &root);
    assert_eq!(words(&r.kernel.invoke(&[]).unwrap()), (0, 1));
}
