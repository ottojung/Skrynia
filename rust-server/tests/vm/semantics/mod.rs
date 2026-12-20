mod br_table;
mod call_indirect;
mod call_indirect_dedup;
mod call_indirect_multi;
mod multi_memory;
mod nested_eval;
mod simd;
mod tail_host_import;

use crate::eval::rig::rig;

// Runs `body` in skrynia_main and returns the eight bytes it stores at 128.
pub fn run(name: &str, items: &str, body: &str) -> Result<Vec<u8>, i32> {
    let root = format!(
        r#"(module
(import "skrynia_v3_3" "write1" (func $sk_write1_0 (param i32 i32) (result i32)))(func $w (param $fd i32)(param $src i32)(param $len i32)(result i32)(local $i i32)(local $r i32)(block $done(loop $lp(br_if $done(i32.ge_u(local.get $i)(local.get $len)))(local.set $r(call $sk_write1_0(local.get $fd)(i32.load8_u(i32.add(local.get $src)(local.get $i)))))(if(i32.lt_s(local.get $r)(i32.const 0))(then(return(local.get $r))))(local.set $i(i32.add(local.get $i)(i32.const 1)))(br $lp)))(local.get $i))
(memory(export "memory") 2)
(table(export "__indirect_function_table") 4 funcref)
{items}
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
{body}
(drop(call $w(local.get $out)(i32.const 128)(i32.const 8)))
(i32.const 0)))"#
    );
    let r = rig(name, &root);
    r.kernel.invoke(&[])
}
