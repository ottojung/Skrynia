mod cache;
mod pending;
mod vm;
pub use cache::Cache;
pub use pending::{HasPending, Pending};
use std::sync::Arc;

pub struct Vm {
    pub engine: wasmi::Engine,
    pub fs: Arc<crate::fs::Fs>,
    pub ram: Arc<crate::ram::Ram>,
    pub fds: crate::fs::table::Table<crate::fs::store::Item>,
    pub cache: Arc<Cache>,
    pub pending: Option<Pending>,
}
