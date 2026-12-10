mod binding;
mod comp;
mod compare;
mod func;
pub(crate) mod link;
mod run;
mod snapshot;
mod start;

/// Host error that marks a suspension of a resumable call.
pub const SUSPEND: &str = "skrynia continuation suspend";

pub fn add(linker: &mut wasmi::Linker<crate::boot::vm::state::Vm>) -> Result<(), String> {
    linker
        .func_wrap(
            "skrynia_v3_1",
            "eval",
            |mut c: wasmi::Caller<'_, crate::boot::vm::state::Vm>,
             code: u64,
             code_size: u64,
             function: i32,
             arg0: i32,
             arg1: i32|
             -> Result<i64, wasmi::Error> {
                run::eval(&mut c, code, code_size, function, arg0, arg1)
            },
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
}
