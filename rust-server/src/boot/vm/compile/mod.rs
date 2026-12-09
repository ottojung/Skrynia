pub fn module(engine: &wasmtime::Engine, code: &[u8]) -> Result<wasmtime::Module, &'static str> {
    wasmtime::Module::new(engine, code).map_err(|_| "invalid")
}
