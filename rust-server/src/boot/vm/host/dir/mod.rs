mod next;
mod open;

pub fn add(linker: &mut wasmi::Linker<crate::boot::vm::state::Vm>) -> Result<(), String> {
    open::add(linker)?;
    next::add(linker)?;
    Ok(())
}
