use super::handle::Fd;
use super::store::Table;

impl<T> Table<T> {
    pub fn remove(&mut self, fd: Fd) -> Option<T> {
        self.live.remove(&fd)
    }
}
