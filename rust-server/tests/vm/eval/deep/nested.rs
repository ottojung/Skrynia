use super::{EVAL, WRITE};
use crate::eval::rig::{rig, wat_data};

/// Nested eval recursion must live on the heap continuation stack.
///
/// The test runs on a deliberately small native stack: without the
/// continuation driver each eval level would add native frames and overflow.
#[test]
fn deeply_nested_eval_runs_on_a_small_native_stack() {
    let child = wat::parse_str(
        r#"(module
          (import "app" "f" (func $f (param i32 i32) (result i32)))
          (func (export "_start") (drop (call $f (i32.const 0) (i32.const 0)))))"#,
    )
    .unwrap();
    let root = format!(
        r#"(module
{EVAL}
{WRITE}
(table(export "__indirect_function_table") 1 funcref)
(memory(export "memory") 2)
(global $depth (mut i64)(i64.const 10000))
(func $cb(param i32 i32)(result i32)
  (if (i64.gt_s (global.get $depth) (i64.const 0))
    (then
      (global.set $depth (i64.sub (global.get $depth) (i64.const 1)))
      (drop (call $e (i64.const 0) (i64.const {len}) (i32.const 0) (i32.const 0) (i32.const 0)))))
  (i32.const 0))
(elem(i32.const 0) func $cb)
{data}
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
  (local $r i64)
  (local.set $r (call $e (i64.const 0) (i64.const {len}) (i32.const 0) (i32.const 0) (i32.const 0)))
  (i64.store (i32.const 128) (local.get $r))
  (i64.store (i32.const 136) (global.get $depth))
  (drop (call $w (local.get $out) (i32.const 128) (i32.const 16)))
  (i32.const 0)))"#,
        len = child.len(),
        data = wat_data(0, &child),
    );
    let handle = std::thread::Builder::new()
        .stack_size(1024 * 1024)
        .spawn(move || {
            let r = rig("deep-nested", &root);
            let out = r.kernel.invoke(&[]).unwrap();
            let status = i64::from_le_bytes(out[0..8].try_into().unwrap());
            let depth = i64::from_le_bytes(out[8..16].try_into().unwrap());
            (status, depth)
        })
        .unwrap();
    assert_eq!(handle.join().unwrap(), (0, 0));
}
