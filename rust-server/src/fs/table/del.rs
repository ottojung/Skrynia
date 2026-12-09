use super::handle::Fd;
use super::store::Table;

impl<T> Table<T> {
    pub fn remove(&mut self, fd: Fd) -> Option<T> {
        if fd.0 < 0 {
            return None;
        }
        // Taking the value leaves the slot empty: closing an already
        // closed or never-issued identifier fails without side effects.
        self.slots.get_mut(fd.0 as usize).and_then(Option::take)
    }
}
