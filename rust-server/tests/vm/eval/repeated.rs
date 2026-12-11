use super::call::WRITE;
use super::rig::{rig, wat_data};

const CHILD: &str =
    r#"(module(func(export "skrynia_main")(param i32 i32)(result i32)(i32.const 0)))"#;
const TRAPPING: &str =
    r#"(module(func(export "skrynia_main")(param i32 i32)(result i32)unreachable))"#;

#[test]
fn repeated_children_do_not_accumulate_instances() {
    let child = wat::parse_str(CHILD).unwrap();
    let root = format!(
        r#"(module (import "skrynia_v3_2" "eval" (func $e(param i64 i64 i32 i32)(result i64))) {WRITE} (memory(export "memory") 1) {data} (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (local $a i64)(local $i i32) (block $done(loop $again (br_if $done(i32.ge_u(local.get $i)(i32.const 32))) (local.set $a(call $e(i64.const 0)(i64.const {len})(local.get $in)(local.get $out))) (br_if $done(i64.ne(local.get $a)(i64.const 0))) (local.set $i(i32.add(local.get $i)(i32.const 1))) (br $again))) (i64.store(i32.const 128)(local.get $a)) (i64.store(i32.const 136)(i64.extend_i32_u(local.get $i))) (drop(call $w(local.get $out)(i32.const 128)(i32.const 16))) (i32.const 0)))"#,
        len = child.len(),
        data = wat_data(0, &child),
    );
    let r = rig("repeated", &root);
    let out = r.kernel.invoke(&[]).unwrap();
    assert_eq!(i64::from_le_bytes(out[0..8].try_into().unwrap()), 0);
    assert_eq!(i64::from_le_bytes(out[8..16].try_into().unwrap()), 32);
    assert_eq!(
        r.kernel.cached_modules(),
        1,
        "identical modules memoized once"
    );
}

#[test]
fn each_eval_snapshots_its_own_code_bytes() {
    let good = wat::parse_str(CHILD).unwrap();
    let bad = wat::parse_str(TRAPPING).unwrap();
    let root = format!(
        r#"(module (import "skrynia_v3_2" "eval" (func $e(param i64 i64 i32 i32)(result i64))) {WRITE} (memory(export "memory") 2) {da} {db} (func(export "skrynia_main")(param $in i32)(param $out i32)(result i32) (local $a i64)(local $b i64) (local.set $a(call $e(i64.const 0)(i64.const {la})(local.get $in)(local.get $out))) (local.set $b(call $e(i64.const 8192)(i64.const {lb})(local.get $in)(local.get $out))) (i64.store(i32.const 128)(local.get $a)) (i64.store(i32.const 136)(local.get $b)) (drop(call $w(local.get $out)(i32.const 128)(i32.const 16))) (i32.const 0)))"#,
        da = wat_data(0, &good),
        db = wat_data(8192, &bad),
        la = good.len(),
        lb = bad.len(),
    );
    let r = rig("snapshot", &root);
    let out = r.kernel.invoke(&[]).unwrap();
    assert_eq!(i64::from_le_bytes(out[0..8].try_into().unwrap()), 0);
    assert_eq!(i64::from_le_bytes(out[8..16].try_into().unwrap()), -5);
}
