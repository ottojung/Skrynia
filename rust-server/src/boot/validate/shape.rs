// ABI signature notation: i = i32, l = i64; all other types are forbidden.
pub fn matches(ty: &wasmi::FuncType, params: &str, results: &str) -> bool {
    fn letter(v: wasmi::ValType) -> char {
        match v {
            wasmi::ValType::I32 => 'i',
            wasmi::ValType::I64 => 'l',
            _ => '?',
        }
    }
    let actual_params: String = ty.params().iter().map(|v| letter(*v)).collect();
    let actual_results: String = ty.results().iter().map(|v| letter(*v)).collect();
    actual_params == params && actual_results == results
}
