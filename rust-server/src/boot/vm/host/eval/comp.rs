pub fn compile(
    c: &mut wasmtime::Caller<'_, crate::boot::vm::state::Vm>,
    code: &[u8],
) -> Result<wasmtime::Module, i32> {
    let engine = c.data().engine.clone();
    let cache = c.data().cache.clone();
    cache
        .compile(code, || crate::boot::vm::compile::module(&engine, code))
        .map_err(|e| if e == "invalid" { -3 } else { -5 })
}
