mod child;
mod context;
mod imported;
mod root;
mod tail;

pub fn words(out: &[u8]) -> (i64, i64) {
    (
        i64::from_le_bytes(out[0..8].try_into().unwrap()),
        i64::from_le_bytes(out[8..16].try_into().unwrap()),
    )
}
