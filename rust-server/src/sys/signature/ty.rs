pub fn valid(types: &str) -> bool {
    types.bytes().all(|b| b == b'i' || b == b'l')
}

pub fn values(types: &str) -> impl ExactSizeIterator<Item = wasmi::ValType> + '_ {
    types.bytes().map(|b| {
        if b == b'i' {
            wasmi::ValType::I32
        } else {
            wasmi::ValType::I64
        }
    })
}

/// Checks one count against the engine's `u16` representation.
pub fn engine_count(types: &str, what: &str) -> Result<(), String> {
    if u16::try_from(types.len()).is_err() {
        return Err(format!(
            "signature has {} {what} but the engine represents at most {}",
            types.len(),
            u16::MAX
        ));
    }
    Ok(())
}

pub fn letter(ty: wasmi::ValType) -> char {
    match ty {
        wasmi::ValType::I32 => 'i',
        wasmi::ValType::I64 => 'l',
        _ => '?',
    }
}
