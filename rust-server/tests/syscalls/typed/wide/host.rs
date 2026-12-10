use libskrynia::{EquivalentCall, Syscalls};
use wasmi::Val;

#[test]
fn host_ffi_signature_above_u16_executes() {
    // The host function type has 65536 i32 parameters, beyond the former
    // u16 count and the former u16 frame span.
    const WIDE: usize = 65536;
    let call = EquivalentCall::new("wide", &"i".repeat(WIDE), "i", |args| {
        let sum: i32 = args.iter().map(|v| v.i32().unwrap()).sum();
        Ok(vec![Val::I32(sum)])
    })
    .unwrap();
    let import = format!(
        r#"(import "syscall" "wide" (func $wide {} (result i32)))"#,
        super::params(WIDE)
    );
    let body = format!(
        "(i32.store (i32.const 0) (call $wide {})) (drop (call $w (local.get $out) (i32.const 0) (i32.const 4)))",
        super::args(WIDE)
    );
    let wat = super::super::root(&import, &body);
    let k = super::super::kernel(&wat, Syscalls::optimized([call]).unwrap()).unwrap();
    let expected = (WIDE * (WIDE - 1) / 2) as i32;
    assert_eq!(k.invoke(b"").unwrap(), expected.to_le_bytes());
}
