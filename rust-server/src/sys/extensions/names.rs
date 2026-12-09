/// A name must map to one URL path segment; `.` and `..` are normalized away
/// by URL path handling and an empty name has no segment.
pub(super) fn check(name: &str) -> Result<(), String> {
    if name.is_empty() || name == "." || name == ".." {
        return Err(format!("invalid syscall name: {name:?}"));
    }
    Ok(())
}
