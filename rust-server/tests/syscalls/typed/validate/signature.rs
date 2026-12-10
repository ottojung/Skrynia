use libskrynia::{EquivalentCall, Signature, Syscalls};
use wasmi::Val;

#[test]
fn engine_representation_accepts_signatures_above_u16() {
    let engine = wasmi::Engine::default();
    let wide = "i".repeat(usize::from(u16::MAX) + 1);
    let signature = Signature::new(&wide, &wide).unwrap();
    let func_type = signature.func_type(&engine).unwrap();
    assert_eq!(func_type.params().len(), wide.len());
    assert_eq!(func_type.results().len(), wide.len());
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
