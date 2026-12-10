use super::driver::Driver;
use super::fds::open;
use wasmi::Val;

pub fn invoke(
    kernel: &crate::boot::Kernel,
    input: Box<dyn std::io::Read + Send>,
    output: Box<dyn std::io::Write + Send>,
) -> Result<(), i32> {
    let (mut root, input_fd, output_fd) = open(kernel, input, output)?;
    let (instance, start) = kernel
        .linker
        .instantiate_without_start(&mut root, &kernel.root)
        .map_err(|_| crate::boot::vm::codes::ERR_FAULT)?;
    let main = instance
        .get_func(&root, "skrynia_main")
        .ok_or(crate::boot::vm::codes::ERR_FAULT)?;
    let mut driver = Driver::new(kernel, root, instance);
    if let Some(start) = start {
        driver
            .run(start, vec![], vec![])
            .map_err(|_| crate::boot::vm::codes::ERR_FAULT)?;
    }
    let args = vec![Val::I32(input_fd), Val::I32(output_fd)];
    let values = driver
        .run(main, args, vec![Val::I32(0)])
        .map_err(crate::boot::vm::err::trap)?;
    let status = values
        .first()
        .and_then(Val::i32)
        .ok_or(crate::boot::vm::codes::ERR_INVALID)?;
    match status {
        0 => Ok(()),
        n if n < 0 => Err(n),
        _ => Err(crate::boot::vm::codes::ERR_INVALID),
    }
}
