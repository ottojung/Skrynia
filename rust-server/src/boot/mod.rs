mod ancestry;
mod distinct;
mod engine;
mod exec;
mod kernel_api;
mod pipe;
mod root;
mod validate;
pub mod vm;
pub use exec::Request;
use std::path::Path;
use std::sync::Arc;
use wasmtime::{Engine, Module};

pub struct Kernel {
    engine: Engine,
    root: Module,
    ram: Arc<crate::ram::Ram>,
    fs: Arc<crate::fs::Fs>,
    cache: Arc<vm::state::Cache>,
    pre: wasmtime::InstancePre<vm::state::Vm>,
    version: serde_json::Value,
    syscalls: Arc<crate::Syscalls>,
}

impl Kernel {
    pub fn start(root_wasm: &Path, operator_dir: &Path, user_dir: &Path) -> Result<Self, String> {
        Self::start_with_syscalls(root_wasm, operator_dir, user_dir, crate::Syscalls::empty())
    }
    pub fn start_with_syscalls(
        root_wasm: &Path,
        operator_dir: &Path,
        user_dir: &Path,
        syscalls: crate::Syscalls,
    ) -> Result<Self, String> {
        let ram = crate::ram::Ram::anonymous().map_err(|e| format!("create RAM: {e}"))?;
        Self::start_with_ram(root_wasm, operator_dir, user_dir, syscalls, ram)
    }
    pub fn start_with_roots(
        root_wasm: &Path,
        operator_dir: &Path,
        user_dir: &Path,
    ) -> Result<Self, String> {
        Self::start(root_wasm, operator_dir, user_dir)
    }
}
