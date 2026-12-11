use wasmtime::{Caller, Store};

pub const ERR_INVAL: i64 = -3;
pub const ERR_IO: i64 = -5;

type Vm = crate::boot::vm::state::Vm;
type Table = crate::fs::table::Table<crate::fs::store::Item>;

pub fn execute(
    c: &mut Caller<'_, Vm>,
    module: &wasmtime::Module,
    input_fd: i32,
    output_fd: i32,
    table: Table,
) -> i64 {
    let engine = c.data().engine.clone();
    let mut child = Vm::new(
        engine.clone(),
        c.data().fs.clone(),
        c.data().ram.clone(),
        c.data().cache.clone(),
        c.data().syscalls.clone(),
    );
    child.fds = table;
    let syscalls = child.syscalls.clone();
    let mut store = Store::new(&engine, child);
    let result = super::child::run(&mut store, module, &syscalls, input_fd, output_fd);
    c.data_mut().fds = store.into_data().fds;
    result
}
