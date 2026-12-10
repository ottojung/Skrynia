use wasmi::Config;

// Wasmi's stack limits default to 1000 frames and a 1 MB value stack. Those
// are engine policy, not host bounds: raise them to the representational
// maximum so only host memory remains as the boundary.
pub fn engine_config() -> Config {
    let mut cfg = Config::default();
    cfg.wasm_memory64(true);
    cfg.set_max_recursion_depth(usize::MAX);
    cfg.set_max_stack_height(usize::MAX);
    cfg
}
