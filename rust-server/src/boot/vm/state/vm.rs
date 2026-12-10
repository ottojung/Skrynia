use std::sync::Arc;

impl super::HasPending for super::Vm {
    fn take_pending(&mut self) -> Option<super::Pending> {
        self.pending.take()
    }
}

impl super::Vm {
    pub fn new(
        engine: wasmi::Engine,
        fs: Arc<crate::fs::Fs>,
        ram: Arc<crate::ram::Ram>,
        cache: Arc<super::Cache>,
    ) -> Self {
        Self {
            engine,
            fs,
            ram,
            fds: crate::fs::table::Table::new(),
            cache,
            pending: None,
        }
    }
}
