use wasmtime::Config;

// Select required ABI features only. Wasmtime's inherited stack guard is
// an engine limitation, not a Skrynia policy; see docs/v3/target-abi.md.
pub fn engine_config() -> Config {
    let mut cfg = Config::new();
    cfg.wasm_memory64(true);
    cfg
}
