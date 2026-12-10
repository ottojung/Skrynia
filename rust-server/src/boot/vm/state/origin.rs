use wasmtime::{Caller, Memory, Table};

#[derive(Clone, Copy, Default)]
pub struct Origin {
    pub memory: Option<Memory>,
    pub table: Option<Table>,
}

impl Origin {
    pub fn capture(c: &mut Caller<'_, super::Vm>) -> Self {
        // A direct call to an imported host function has no Wasm caller
        // frame. The suspended root in this store still owns its exports.
        Self {
            memory: c
                .get_export("memory")
                .and_then(|e| e.into_memory())
                .or(c.data().origin.memory),
            table: c
                .get_export("__indirect_function_table")
                .and_then(|e| e.into_table())
                .or(c.data().origin.table),
        }
    }
}
