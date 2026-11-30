pub fn fill_secure(buf: &mut [u8]) -> std::io::Result<()> {
    use std::io::Read;
    let mut f = std::fs::File::open("/dev/urandom")?;
    f.read_exact(buf)
}
pub(crate) fn mask_unused_bits(buf: &mut [u8], bits: u64) {
    let rem = bits % 8;
    if rem != 0
        && let Some(last) = buf.last_mut()
    {
        *last &= (1u8 << rem) - 1;
    }
}
pub fn fill_bits(buf: &mut [u8], bits: u64) -> std::io::Result<()> {
    fill_secure(buf)?;
    mask_unused_bits(buf, bits);
    Ok(())
}
