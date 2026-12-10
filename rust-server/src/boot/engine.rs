use wasmtime::Config;

// Select required ABI features only; keep upstream resource defaults.
pub fn engine_config() -> Config {
    let mut cfg = Config::new();
    cfg.wasm_memory64(true);
    cfg
}
