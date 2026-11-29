use super::rig::{rig, wat_data};

#[test]
fn originating_callback_trap_returns_error_and_parent_recovers() {
    // The supplied callback traps on its first call and would mark $g on a
    // second call. The child calls it twice, so a swallowed trap would leave
    // the mark. The second eval runs a benign child in the same parent.
    let bad = wat::parse_str(
        r#"(module(import "a" "f"(func $f(param i32)(result i32)))(func(export "_start")(drop(call $f(i32.const 1)))(drop(call $f(i32.const 2)))))"#,
    )
    .unwrap();
    let good = wat::parse_str("(module(func(export \"_start\")))").unwrap();
    let root = format!(
        r#"(module
(import "skrynia_v3_1" "eval" (func $e(param i64 i64 i32 i32 i32)(result i64)))
(import "skrynia_v3_1" "write1" (func $sk_write1_0 (param i32 i32) (result i32)))(func $w (param $fd i32)(param $src i32)(param $len i32)(result i32)(local $i i32)(local $r i32)(block $done(loop $lp(br_if $done(i32.ge_u(local.get $i)(local.get $len)))(local.set $r(call $sk_write1_0(local.get $fd)(i32.load8_u(i32.add(local.get $src)(local.get $i)))))(if(i32.lt_s(local.get $r)(i32.const 0))(then(return(local.get $r))))(local.set $i(i32.add(local.get $i)(i32.const 1)))(br $lp)))(local.get $i))
(table(export "__indirect_function_table") 1 funcref)
(memory(export "memory") 2)
(global $g (mut i64)(i64.const 0))
(func $cb(param $arg i32)(result i32)(if(i32.eq(local.get $arg)(i32.const 2))(then(global.set $g(i64.const 99)))) unreachable)
(elem(i32.const 0) func $cb)
{bad_data}
{good_data}
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
(local $a i64)(local $m i64)(local $b i64)
(local.set $a(call $e(i64.const 0)(i64.const {blen})(i32.const 0)(i32.const 0)(i32.const 0)))
(local.set $m(global.get $g))
(local.set $b(call $e(i64.const 4096)(i64.const {glen})(i32.const -1)(i32.const 0)(i32.const 0)))
(i64.store(i32.const 128)(local.get $a))
(i64.store(i32.const 136)(local.get $m))
(i64.store(i32.const 144)(local.get $b))
(drop(call $w(local.get $out)(i32.const 128)(i32.const 24)))
(i32.const 0)))"#,
        blen = bad.len(),
        glen = good.len(),
        bad_data = wat_data(0, &bad),
        good_data = wat_data(4096, &good),
    );
    let r = rig("cb-trap", &root);
    let out = r.kernel.invoke(&[]).unwrap();
    let words: Vec<i64> = out
        .chunks_exact(8)
        .map(|b| i64::from_le_bytes(b.try_into().unwrap()))
        .collect();
    assert_eq!(words.len(), 3, "parent must write all three observations");
    assert_eq!(
        words[0], -5,
        "originating callback trap must propagate as eval -5"
    );
    assert_eq!(words[1], 0, "no child effect after the callback trap");
    assert_eq!(words[2], 0, "same parent must recover and continue");
}
