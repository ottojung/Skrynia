use std::io::Read;

pub(super) fn read(
    reader: &mut dyn Read,
    pos: &mut u64,
    dst: &mut [u8],
) -> Result<usize, &'static str> {
    if dst.is_empty() {
        return Ok(0);
    }
    let n = reader.read(dst).map_err(|_| "io")?;
    if n > dst.len() {
        return Err("io");
    }
    *pos = pos.checked_add(n as u64).ok_or("overflow")?;
    Ok(n)
}
