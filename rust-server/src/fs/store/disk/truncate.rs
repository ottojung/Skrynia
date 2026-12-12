use super::{Fs, Item};

impl Fs {
    pub fn truncate_fd(
        &self,
        fds: &mut crate::fs::table::Table<Item>,
        fd: crate::fs::Fd,
        min: i64,
        max: i64,
    ) -> Result<(), &'static str> {
        let bounds = crate::fs::Bounds::new(min, max)?;
        match fds.get(fd) {
            Some(Item::Input(_) | Item::Output(_)) => Err("perm"),
            Some(Item::Ram(_)) => self.ram.truncate_bounded(bounds),
            Some(Item::File(e)) => crate::fs::disk::truncate(e, bounds),
            Some(Item::Dir(_)) => Err("unsupported"),
            None => Err("badfd"),
        }
    }
}
