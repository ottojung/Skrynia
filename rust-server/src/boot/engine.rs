use wasmtime::Config;

// Wasmtime's default synchronous stack guard remains an engine dependency
// gap. Raising it above the actual caller stack is not a safe replacement.
pub fn engine_config() -> Config {
    let mut cfg = Config::new();
    cfg.wasm_memory64(true);
    cfg
}
