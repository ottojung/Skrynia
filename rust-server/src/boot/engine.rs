use wasmtime::Config;

// Wasmtime's 512 KiB default is a dependency default, not an engine or ABI
// limit. The HTTP worker explicitly allocates WORKER_STACK_SIZE for every
// invocation (http/handle/worker.rs); host pages are committed only as
// touched. The wasm guard is derived from that same allocation, minus the
// reserve below, never from the dependency default. Keep the guard: it is
// relative to the current stack pointer, so it traps wasm before it reaches
// the bottom of this allocation. The reserve covers host frames that run
// between wasm entries (snapshot, validation, compilation and trampolines);
// those are not guard-checked, and actual native exhaustion aborts instead
// of trapping. A fresh store created by nested eval re-derives its guard
// from the then-current stack pointer (Wasmtime 27 sync stores), so depth
// already consumed by a parent is not charged to the child; that residual
// is an engine gap documented in docs/v3/target-abi.md, not a kernel cap.
// Direct Kernel::invoke callers outside the HTTP worker must run on a
// thread with at least WORKER_STACK_SIZE, or the guard (derived for that
// allocation) may not trip before the smaller native stack does.
pub const WORKER_STACK_SIZE: usize = 256 * 1024 * 1024;
const HOST_STACK_RESERVE: usize = 64 * 1024 * 1024;

// Select required ABI features only, plus the derived guard above.
pub fn engine_config() -> Config {
    let mut cfg = Config::new();
    cfg.wasm_memory64(true);
    cfg.max_wasm_stack(WORKER_STACK_SIZE - HOST_STACK_RESERVE);
    cfg
}
