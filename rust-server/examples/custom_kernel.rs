fn main() -> Result<(), Box<dyn std::error::Error>> {
    libskrynia::run_optimized(|| {
        Ok(libskrynia::Syscalls::optimized([
            libskrynia::EquivalentCall::new("double", "i", "i", |args| {
                Ok(vec![wasmi::Val::I32(
                    args[0].i32().unwrap().wrapping_mul(2),
                )])
            })?,
        ])?)
    })
}
