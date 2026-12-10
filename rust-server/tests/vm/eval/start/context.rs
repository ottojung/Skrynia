use crate::eval::rig::{rig, wat_data};
use crate::eval::start::{EVAL, WRITE};

#[test]
fn directly_selected_eval_uses_originating_memory() {
    let inner = wat::parse_str(r#"(module (func (export "_start")))"#).unwrap();
    let outer = wat::parse_str(format!(
        r#"(module (import "app" "f" (func $f (param i64 i64 i32 i32 i32) (result i64)))
          (func (export "_start")
            (if (i64.ne (call $f (i64.const 4096)(i64.const {})(i32.const -1)(i32.const 0)(i32.const 0))
                        (i64.const 0)) (then unreachable))))"#, inner.len()
    )).unwrap();
    let root = format!(
        r#"(module
{EVAL}
{WRITE}
(table(export "__indirect_function_table") 1 funcref)
(memory(export "memory") 2)
(elem(i32.const 0) func $e)
{outer_data}
{inner_data}
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
  (local $r i64)
  (local.set $r (call $e (i64.const 0)(i64.const {olen})(i32.const 0)(i32.const 0)(i32.const 0)))
  (i64.store (i32.const 128) (local.get $r))
  (drop (call $w (local.get $out)(i32.const 128)(i32.const 8)))
  (i32.const 0)))"#,
        olen = outer.len(),
        inner_data = wat_data(4096, &inner),
        outer_data = wat_data(0, &outer),
    );
    let r = rig("direct-eval-context", &root);
    let out = r.kernel.invoke(&[]).unwrap();
    assert_eq!(i64::from_le_bytes(out.try_into().unwrap()), 0);
}
