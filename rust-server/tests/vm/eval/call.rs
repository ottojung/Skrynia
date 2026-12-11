use super::rig::{rig, wat_data};

pub const WRITE: &str = r#"(import "skrynia_v3_2" "write1" (func $sk_write1_0 (param i32 i32) (result i32)))(func $w (param $fd i32)(param $src i32)(param $len i32)(result i32)(local $i i32)(local $r i32)(block $done(loop $lp(br_if $done(i32.ge_u(local.get $i)(local.get $len)))(local.set $r(call $sk_write1_0(local.get $fd)(i32.load8_u(i32.add(local.get $src)(local.get $i)))))(if(i32.lt_s(local.get $r)(i32.const 0))(then(return(local.get $r))))(local.set $i(i32.add(local.get $i)(i32.const 1)))(br $lp)))(local.get $i))"#;

/// Evaluate `child` with the root's own input/output descriptors. Returns
/// the eval status and any bytes the child wrote to the output descriptor
/// (the trailing 8-byte status record written by the root is stripped).
pub fn call(name: &str, child: &str, input: &[u8]) -> (i64, Vec<u8>) {
    let code = wat::parse_str(child).unwrap();
    let root = format!(
        r#"(module
(import "skrynia_v3_2" "eval" (func $e(param i64 i64 i32 i32)(result i64)))
{WRITE}
(memory(export "memory") 2)
{data}
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
(local $r i64)
(local.set $r(call $e(i64.const 0)(i64.const {len})(local.get $in)(local.get $out)))
(i64.store(i32.const 128)(local.get $r))
(drop(call $w(local.get $out)(i32.const 128)(i32.const 8)))
(i32.const 0)))"#,
        len = code.len(),
        data = wat_data(0, &code),
    );
    let r = rig(name, &root);
    let out = r.kernel.invoke(input).unwrap();
    assert!(out.len() >= 8, "eval status record must be written");
    let (body, status) = out.split_at(out.len() - 8);
    (
        i64::from_le_bytes(status.try_into().unwrap()),
        body.to_vec(),
    )
}
