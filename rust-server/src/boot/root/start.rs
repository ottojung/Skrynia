impl crate::boot::Kernel {
    pub(crate) fn start_with_ram(
        root_wasm: &std::path::Path,
        operator_dir: &std::path::Path,
        user_dir: &std::path::Path,
        syscalls: crate::Syscalls,
        ram: crate::ram::Ram,
    ) -> Result<Self, String> {
        let cfg = crate::boot::engine::engine_config();
        let engine = wasmtime::Engine::new(&cfg).map_err(|e| format!("engine: {e}"))?;
        let bytes = super::bytes(root_wasm)?;
        let root = crate::boot::vm::compile::module(&engine, &bytes)
            .map_err(|e| format!("compile root: {e}"))?;
        crate::boot::validate::check(&root)?;
        let signatures = syscalls.signatures();
        crate::boot::validate::check_syscalls(&root, &signatures)?;
        let version = crate::sys::version::info(&signatures)?;
        let mut linker = wasmtime::Linker::new(&engine);
        crate::boot::vm::link::root::add(&mut linker)?;
        syscalls.link(&mut linker, &root)?;
        let pre = linker.instantiate_pre(&root).map_err(|e| e.to_string())?;
        let operator = std::sync::Arc::new(crate::fs::root::Root::open(operator_dir)?);
        let user = std::sync::Arc::new(crate::fs::root::Root::open(user_dir)?);
        crate::boot::distinct::ensure_distinct(&operator, &user, operator_dir, user_dir)?;
        let ram = std::sync::Arc::new(ram);
        let fs = std::sync::Arc::new(crate::fs::Fs::new(operator, user, ram.clone()));
        let cache = std::sync::Arc::new(crate::boot::vm::state::Cache::new());
        Ok(Self {
            engine,
            root,
            ram,
            fs,
            cache,
            pre,
            version,
            syscalls: std::sync::Arc::new(syscalls),
        })
    }
}
