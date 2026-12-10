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

pub fn letter(ty: wasmi::ValType) -> char {
    match ty {
        wasmi::ValType::I32 => 'i',
        wasmi::ValType::I64 => 'l',
        _ => '?',
    }
}
