use std::path::{Component, Path, PathBuf};

// Relative-path grammar is defined machine semantics: qualified UTF-8,
// no NUL, no empty segments, no trailing slash, no absolute or `..` escape.
// Total and component lengths are not kernel policy: actual host limits
// (e.g. NAME_MAX) surface as host errors from the descriptor-relative walk.
pub fn clean_relative(path: &Path) -> Result<PathBuf, &'static str> {
    if path.as_os_str().is_empty() {
        return Err("empty");
    }
    let s = path.as_os_str().as_encoded_bytes();
    if s.contains(&0) {
        return Err("null");
    }
    if std::str::from_utf8(s).is_err() || s.windows(2).any(|w| w == b"//") || s.ends_with(b"/") {
        return Err("invalid");
    }
    if path.is_absolute() {
        return Err("absolute");
    }
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Normal(p) => out.push(p),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err("escape");
            }
        }
    }
    if out.as_os_str().is_empty() {
        return Err("empty");
    }
    Ok(out)
}

pub fn join(base: &Path, rel: &Path) -> Result<PathBuf, &'static str> {
    Ok(base.join(clean_relative(rel)?))
}
