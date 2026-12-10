use super::handle::Fd;
use std::collections::HashMap;

// Issue nonnegative i32 identifiers once per table. Only live descriptors
// occupy entries; closing a descriptor releases its resource and metadata.
pub struct Table<T> {
    pub(super) live: HashMap<Fd, T>,
    next: u32,
}

impl<T> Table<T> {
    pub fn new() -> Self {
        Self {
            live: HashMap::new(),
            next: 0,
        }
    }
    pub fn insert(&mut self, val: T) -> Result<Fd, &'static str> {
        let fd = Fd(i32::try_from(self.next).map_err(|_| "limit")?);
        self.live.try_reserve(1).map_err(|_| "nospace")?;
        self.live.insert(fd, val);
        self.next += 1;
        Ok(fd)
    }
}

impl<T> Default for Table<T> {
    fn default() -> Self {
        Self::new()
    }
}
