use super::{EVAL, WRITE};
use crate::eval::rig::{rig, wat_data};

#[test]
fn nested_direct_eval_recovers_origin_table_after_trap() {
    let bad = wat::parse_str(r#"(module(func(export "_start")unreachable))"#).unwrap();
    let good = wat::parse_str(
        r#"(module(import "app" "f" (func $f(param i32)(result i32)))
(func(export "_start")(if(i32.ne(call $f(i32.const 41))(i32.const 42))(then unreachable))))"#,
    )
    .unwrap();
    let outer = wat::parse_str(format!(
        r#"(module(import "app" "eval" (func $f(param i64 i64 i32 i32 i32)(result i64)))
(func(export "_start")
  (if(i64.ne(call $f(i64.const 4096)(i64.const {})(i32.const -1)(i32.const 0)(i32.const 0))(i64.const -5))(then unreachable))
  (if(i64.ne(call $f(i64.const 8192)(i64.const {})(i32.const 1)(i32.const 0)(i32.const 0))(i64.const 0))(then unreachable))))"#,
        bad.len(), good.len()
    )).unwrap();
    let root = format!(
        r#"(module
{EVAL}
{WRITE}
(memory(export "memory") 2)
(table(export "__indirect_function_table") 2 funcref)
(global $hits (mut i64)(i64.const 0))
(func $mark(param i32)(result i32)(global.set $hits(i64.add(global.get $hits)(i64.const 1)))(i32.add(local.get 0)(i32.const 1)))
(elem(i32.const 0) func $e $mark)
{}
{}
{}
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
(i64.store(i32.const 128)(call $e(i64.const 0)(i64.const {})(i32.const 0)(i32.const 0)(i32.const 0)))
(i64.store(i32.const 136)(global.get $hits))
(drop(call $w(local.get $out)(i32.const 128)(i32.const 16)))
(i32.const 0)))"#,
        wat_data(0, &outer),
        wat_data(4096, &bad),
        wat_data(8192, &good),
        outer.len()
    );
    let r = rig("nested-direct-recovery", &root);
    let out = r.kernel.invoke(&[]).unwrap();
    assert_eq!(out.len(), 16);
    assert_eq!(i64::from_le_bytes(out[0..8].try_into().unwrap()), 0);
    assert_eq!(i64::from_le_bytes(out[8..16].try_into().unwrap()), 1);
}
