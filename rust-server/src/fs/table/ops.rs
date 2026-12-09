use super::handle::Fd;
use super::store::Table;

impl<T> Table<T> {
    pub fn get(&self, fd: Fd) -> Option<&T> {
        if fd.0 < 0 {
            return None;
        }
        self.slots.get(fd.0 as usize).and_then(Option::as_ref)
    }
    pub fn get_mut(&mut self, fd: Fd) -> Option<&mut T> {
        if fd.0 < 0 {
            return None;
        }
        self.slots.get_mut(fd.0 as usize).and_then(Option::as_mut)
    }
}
