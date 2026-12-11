mod child;
mod comp;
mod entry;
mod run;
mod snapshot;

pub fn add(linker: &mut wasmtime::Linker<crate::boot::vm::state::Vm>) -> Result<(), String> {
    linker
        .func_wrap(
            "skrynia_v3_2",
            "eval",
            |mut c: wasmtime::Caller<'_, crate::boot::vm::state::Vm>,
             code: u64,
             code_size: u64,
             input_fd: i32,
             output_fd: i32|
             -> i64 { run::eval(&mut c, code, code_size, input_fd, output_fd) },
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
}
