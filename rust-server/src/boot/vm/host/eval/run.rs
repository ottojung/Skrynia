use wasmtime::Caller;

const ERR_INVAL: i64 = -3;

pub fn eval(
    c: &mut Caller<'_, crate::boot::vm::state::Vm>,
    code: u64,
    code_size: u64,
    input_fd: i32,
    output_fd: i32,
) -> i64 {
    let bytes = match super::snapshot::snapshot(c, code, code_size) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let module = match super::comp::compile(c, &bytes) {
        Ok(m) => m,
        Err(e) => return e as i64,
    };
    if crate::boot::validate::check(&module).is_err() {
        return ERR_INVAL;
    }
    let signatures = c.data().syscalls.signatures();
    if crate::boot::validate::check_syscalls(&module, &signatures).is_err() {
        return ERR_INVAL;
    }
    // Move the request descriptor table into the child store and restore it
    // on every outcome, including traps. Handle identity and cursors are
    // unchanged across the call; eval never closes descriptors implicitly.
    let table = std::mem::replace(&mut c.data_mut().fds, crate::fs::table::Table::new());
    super::entry::execute(c, &module, input_fd, output_fd, table)
}
