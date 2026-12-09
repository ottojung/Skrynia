use wasmtime::Config;

// Host scratch-allocation guard for fixed host helpers; not an ABI quota.
pub const MAX_IO: u32 = 64 * 1024 * 1024;

// Wasmtime 27's own default wasm stack limit is 512 KiB
// (wasmtime/src/config.rs). That is the actual engine constraint and it fits
// the 2 MiB default stack of Tokio worker threads, where eval runs. The
// kernel does not set a stricter or larger value.
pub fn engine_config() -> Config {
    let mut cfg = Config::new();
    cfg.wasm_memory64(true);
    cfg
}
