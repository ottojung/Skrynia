use wasmi::Store;

pub fn open(
    kernel: &crate::boot::Kernel,
    input: Box<dyn std::io::Read + Send>,
    output: Box<dyn std::io::Write + Send>,
) -> Result<(Store<crate::boot::vm::state::Vm>, i32, i32), i32> {
    let engine = kernel.engine().clone();
    let vm = crate::boot::vm::state::Vm::new(
        engine.clone(),
        kernel.fs().clone(),
        kernel.ram().clone(),
        kernel.cache().clone(),
    );
    let mut root = Store::new(&engine, vm);
    let input = crate::fs::store::item::Input::new(input);
    let output = crate::fs::store::item::Output::new(output);
    let input_fd = root
        .data_mut()
        .fds
        .insert(crate::fs::store::Item::Input(input))
        .map_err(|_| crate::boot::vm::codes::ERR_LIMIT)?;
    let output_fd = root
        .data_mut()
        .fds
        .insert(crate::fs::store::Item::Output(output))
        .map_err(|_| crate::boot::vm::codes::ERR_LIMIT)?;
    Ok((root, input_fd.0, output_fd.0))
}
