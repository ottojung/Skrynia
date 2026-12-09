mod start;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::{io::Read, path::Path};
pub fn bytes(path: &Path) -> Result<Vec<u8>, String> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    options.custom_flags(libc::O_NONBLOCK);
    let mut file = options.open(path).map_err(|e| format!("open root: {e}"))?;
    let meta = file.metadata().map_err(|e| format!("stat root: {e}"))?;
    if !meta.is_file() {
        return Err("root must be a regular file".into());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|e| format!("read root: {e}"))?;
    Ok(bytes)
}
