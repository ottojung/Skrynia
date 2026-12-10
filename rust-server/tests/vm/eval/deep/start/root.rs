use crate::eval::deep::{EVAL, WRITE};
use crate::eval::rig::{rig, wat_data};

#[test]
fn root_start_section_eval_resumes_through_the_driver() {
    let child = wat::parse_str(
        r#"(module
          (import "app" "f" (func $f))
          (func (export "_start") (call $f)))"#,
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
(func $init (drop (call $e (i64.const 0)(i64.const {len})(i32.const 0)(i32.const 0)(i32.const 0))))
(start $init)
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
  (i64.store (i32.const 128) (global.get $hits))
  (drop (call $w (local.get $out)(i32.const 128)(i32.const 8)))
  (i32.const 0)))"#,
        len = child.len(),
        data = wat_data(0, &child),
    );
    let r = rig("start-root", &root);
    let out = r.kernel.invoke(&[]).unwrap();
    assert_eq!(i64::from_le_bytes(out[..8].try_into().unwrap()), 1);
}
