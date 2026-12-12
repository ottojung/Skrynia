#[derive(Clone, Copy)]
pub(crate) struct Bounds {
    min: u64,
    max: u64,
}

impl Bounds {
    pub(crate) fn new(min: i64, max: i64) -> Result<Self, &'static str> {
        if min < -1 || max < -1 {
            return Err("invalid");
        }
        let min = u64::try_from(min).unwrap_or(0);
        let max = u64::try_from(max).unwrap_or(u64::MAX);
        if min > max {
            return Err("invalid");
        }
        Ok(Self { min, max })
    }

    pub(crate) fn clamp(self, length: u64) -> u64 {
        length.clamp(self.min, self.max)
    }
}
