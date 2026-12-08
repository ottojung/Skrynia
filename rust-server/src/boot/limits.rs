use wasmtime::Config;

pub const MAX_WASM_STACK: usize = 512 * 1024;
// Host scratch-allocation guard for fixed host helpers; not an ABI quota.
pub const MAX_IO: u32 = 64 * 1024 * 1024;
// Queue admission bound while the four compile workers are occupied.
pub const MAX_COMPILE_QUEUE_MS: u64 = 3500;
// Hard CPU guard for one compile worker, in seconds.
pub const MAX_COMPILE_CPU_SECS: u64 = 4;
// Host-safety wall for one compile worker; not an execution budget. It must
// outlast the CPU guard plus ordinary scheduling delay.
pub const MAX_COMPILE_WALL_MS: u64 = 15_000;

pub fn engine_config() -> Result<Config, String> {
    let mut cfg = Config::new();
    cfg.max_wasm_stack(MAX_WASM_STACK);
    cfg.wasm_memory64(true);
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_wall_outlasts_cpu_guard() {
        assert!(MAX_COMPILE_WALL_MS > MAX_COMPILE_CPU_SECS * 1000);
    }
}
