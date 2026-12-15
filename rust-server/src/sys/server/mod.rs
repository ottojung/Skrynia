mod listen;
mod shutdown;
/// Run the HTTP reference implementation.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    launch(|| Ok(super::extensions::Syscalls::from_env()?))
}

/// Run an equivalent implementation instead of the HTTP reference transport.
pub fn run_optimized(
    configure: impl FnOnce() -> Result<super::extensions::Syscalls, Box<dyn std::error::Error>>,
) -> Result<(), Box<dyn std::error::Error>> {
    launch(configure)
}

fn launch(
    configure: impl FnOnce() -> Result<super::extensions::Syscalls, Box<dyn std::error::Error>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = crate::conf::Config::from_env()?;
    // The provider can attach during discovery. Publish the new RAM inode
    // before discovering remote functions.
    let ram = match std::env::var_os("SKRYNIA_RAM_DIR") {
        Some(dir) => crate::ram::Ram::create_named(std::path::Path::new(&dir))?,
        None => crate::ram::Ram::anonymous()?,
    };
    let syscalls = configure()?;
    let kernel = crate::boot::Kernel::start_with_ram(
        &cfg.root_wasm,
        &cfg.operator_dir,
        &cfg.user_dir,
        syscalls,
        ram,
    )?;
    tokio::runtime::Runtime::new()?.block_on(listen::serve(kernel))
}
