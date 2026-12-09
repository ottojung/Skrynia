// Identifiers are issued monotonically (0, 1, 2, ...) and never reused
// within a table, so a closed handle can never alias a later live
// resource: its slot stays empty and lookup fails as a bad descriptor.
// The only capacity bound is the i32 representational range of the ABI
// identifier itself; there is no separate slot or generation policy.
use super::handle::Fd;

pub struct Table<T> {
    pub(super) slots: Vec<Option<T>>,
}

impl<T> Table<T> {
    pub fn new() -> Self {
        Self { slots: Vec::new() }
    }
    pub fn insert(&mut self, val: T) -> Result<Fd, &'static str> {
        let i = self.slots.len();
        if i > i32::MAX as usize {
            return Err("limit");
        }
        self.slots.push(Some(val));
        Ok(Fd(i as i32))
    }
}

impl<T> Default for Table<T> {
    fn default() -> Self {
        Self::new()
    }
}
