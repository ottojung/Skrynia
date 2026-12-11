type Vm = crate::boot::vm::state::Vm;

pub fn add(linker: &mut wasmtime::Linker<Vm>) -> Result<(), String> {
    linker
        .func_wrap(
            "skrynia_v3_2",
            "rename",
            |mut c: wasmtime::Caller<'_, Vm>, ap: u64, al: u64, bp: u64, bl: u64| -> i32 {
                let a = match crate::boot::vm::host::memory::read(&mut c, ap, al) {
                    Ok(x) => x,
                    Err(e) => return e,
                };
                let b = match crate::boot::vm::host::memory::read(&mut c, bp, bl) {
                    Ok(x) => x,
                    Err(e) => return e,
                };
                match c.data().fs.rename(None, &a, &b) {
                    Ok(()) => 0,
                    Err(e) => crate::boot::vm::host::memory::map_fs(e),
                }
            },
        )
        .map_err(|e| e.to_string())?;
    Ok(())
}
