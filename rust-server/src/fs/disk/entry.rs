use std::fs::File;
use std::sync::RwLock;

pub struct Entry {
    pub(super) file: File,
    pub(super) can_read: bool,
    pub(super) can_write: bool,
    // Opened inode, not the path; remains valid through unlink and rename.
    pub(super) mutation: &'static RwLock<()>,
}
