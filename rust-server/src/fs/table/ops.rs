use super::handle::Fd;
use super::store::Table;

impl<T> Table<T> {
    pub fn get(&self, fd: Fd) -> Option<&T> {
        self.live.get(&fd)
    }
    pub fn get_mut(&mut self, fd: Fd) -> Option<&mut T> {
        self.live.get_mut(&fd)
    }
}
