use wasmi::{Caller, Error};

const ERR_INVAL: i64 = -3;

/// Prepares one evaluated module and suspends the caller for the driver.
///
/// All work that can fail with an ABI status is done here, before suspending.
pub fn eval(
    c: &mut Caller<'_, crate::boot::vm::state::Vm>,
    code: u64,
    code_size: u64,
    function: i32,
    arg0: i32,
    arg1: i32,
) -> Result<i64, Error> {
    if function < -1 || (function == -1 && (arg0 != 0 || arg1 != 0)) {
        return Ok(ERR_INVAL);
    }
    let bytes = match super::snapshot::snapshot(c, code, code_size) {
        Ok(v) => v,
        Err(e) => return Ok(e),
    };
    let selected = match super::func::select(c, function) {
        Ok(v) => v,
        Err(e) => return Ok(e as i64),
    };
    let module = match super::comp::compile(c, &bytes) {
        Ok(m) => m,
        Err(e) => return Ok(e as i64),
    };
    let binding = match super::binding::single(&module) {
        Ok(v) => v,
        Err(e) => return Ok(e as i64),
    };
    if let Err(e) = super::compare::compatible(binding.as_ref(), selected.as_ref()) {
        return Ok(e as i64);
    }
    let exported_start = match super::start::validate(&module, &bytes) {
        Ok(v) => v,
        Err(e) => return Ok(e),
    };
    let func = selected.map(|s| s.func);
    c.data_mut().pending = Some(crate::boot::vm::state::Pending::Eval {
        module,
        binding,
        func,
        exported_start,
    });
    Err(Error::new(super::SUSPEND))
}
