mod cache;
mod origin;
mod vm;
pub use cache::Cache;
pub use origin::Origin;
use std::sync::Arc;

pub struct Vm {
    pub engine: wasmtime::Engine,
    pub fs: Arc<crate::fs::Fs>,
    pub ram: Arc<crate::ram::Ram>,
    pub fds: crate::fs::table::Table<crate::fs::store::Item>,
    pub cache: Arc<Cache>,
    pub origin: Origin,
}
