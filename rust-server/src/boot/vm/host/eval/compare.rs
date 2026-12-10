use super::func::Selected;
use wasmi::{FuncType, ValType};

pub fn same(a: &FuncType, b: &FuncType) -> bool {
    fn codes(types: &[ValType]) -> Vec<u8> {
        types
            .iter()
            .map(|v| match v {
                ValType::I32 => 1,
                ValType::I64 => 2,
                _ => 0,
            })
            .collect()
    }
    codes(a.params()) == codes(b.params()) && codes(a.results()) == codes(b.results())
}

pub fn compatible(binding: Option<&FuncType>, selected: Option<&Selected>) -> Result<(), i32> {
    match (binding, selected) {
        (None, None) => Ok(()),
        (Some(b), Some(s)) if same(b, &s.ty) => Ok(()),
        _ => Err(-3),
    }
}
