use super::entry::{ERR_INVAL, ERR_IO};
use wasmtime::{Module, Store};

type Vm = crate::boot::vm::state::Vm;

pub fn run(
    store: &mut Store<Vm>,
    module: &Module,
    syscalls: &crate::Syscalls,
    input_fd: i32,
    output_fd: i32,
) -> i64 {
    let mut linker = wasmtime::Linker::new(store.engine());
    if crate::boot::vm::link::root::add(&mut linker).is_err()
        || syscalls.link(&mut linker, module).is_err()
    {
        return ERR_IO;
    }
    let pre = match linker.instantiate_pre(module) {
        Ok(v) => v,
        Err(_) => return ERR_IO,
    };
    let instance = match pre.instantiate(&mut *store) {
        Ok(v) => v,
        Err(_) => return ERR_IO,
    };
    let f: wasmtime::TypedFunc<(i32, i32), i32> =
        match instance.get_typed_func(&mut *store, "skrynia_main") {
            Ok(v) => v,
            Err(_) => return ERR_IO,
        };
    match f.call(&mut *store, (input_fd, output_fd)) {
        Ok(0) => 0,
        Ok(n) if n < 0 => i64::from(n),
        Ok(_) => ERR_INVAL,
        Err(_) => ERR_IO,
    }
}
