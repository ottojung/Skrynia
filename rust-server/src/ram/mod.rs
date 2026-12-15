use std::fs::File;
mod backing;
mod bytes;
#[cfg(test)]
mod concurrent;
mod io;
#[cfg(test)]
mod regrow;
mod resize;
#[cfg(test)]
mod retained;
#[cfg(test)]
mod tests;

#[derive(Debug)]
pub struct Ram {
    file: File,
    // The owner descriptor keeps the instance's liveness lock.
    // A named owner also keeps the directory exclusively locked.
    _directory: Option<File>,
    attached: bool,
}

impl Default for Ram {
    fn default() -> Self {
        Self::new()
    }
}

impl Ram {
    pub fn new() -> Self {
        Self::anonymous().expect("create shared RAM")
    }
    pub fn truncate(&self, min: i64, max: i64) -> Result<(), &'static str> {
        self.truncate_bounded(crate::fs::Bounds::new(min, max)?)
    }
    pub fn len(&self) -> u64 {
        self.file.metadata().expect("RAM backing metadata").len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
