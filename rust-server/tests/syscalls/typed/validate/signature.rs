use libskrynia::{EquivalentCall, Signature, Syscalls};
use wasmi::Val;

#[test]
fn engine_representation_rejects_oversized_signature_without_panicking() {
    let engine = wasmi::Engine::default();
    let max = "i".repeat(usize::from(u16::MAX));
    let signature = Signature::new(&max, &max).unwrap();
    assert!(signature.func_type(&engine).is_ok());

    let over = "i".repeat(usize::from(u16::MAX) + 1);
    let signature = Signature::new(&over, "").unwrap();
    assert!(signature.func_type(&engine).is_err());
    let signature = Signature::new("", &over).unwrap();
    assert!(signature.func_type(&engine).is_err());
}

#[test]
fn malformed_signature_is_rejected_before_invocation() {
    let wat = super::super::root(super::super::MIX_IMPORT, super::super::MIX_BODY);
    assert!(super::super::super::kernel(&wat, Syscalls::empty()).is_err());
    let wrong_args = Syscalls::optimized([EquivalentCall::new("mix", "il", "li", |_| {
        Ok(vec![Val::I64(0), Val::I32(0)])
    })
    .unwrap()])
    .unwrap();
    assert!(super::super::super::kernel(&wat, wrong_args).is_err());
    for results in [vec![Val::I64(0)], vec![Val::I32(0), Val::I32(0)]] {
        let calls = Syscalls::optimized([EquivalentCall::new("mix", "ili", "li", move |_| {
            Ok(results.clone())
        })
        .unwrap()])
        .unwrap();
        assert!(
            super::super::super::kernel(&wat, calls)
                .unwrap()
                .invoke(b"")
                .is_err()
        );
    }
}
