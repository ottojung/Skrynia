// A descriptor is a simple nonnegative i32 identifier issued by the
// table. Negative values are never issued: they are the ABI error range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fd(pub i32);
