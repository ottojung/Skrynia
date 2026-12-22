mod deep;
mod guest;
mod ops;
mod paths;

use libskrynia::boot::Kernel;
use std::ffi::CString;
use std::os::fd::{FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};

pub const LEVELS: usize = 2100;

pub fn dirs(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("operator")).unwrap();
    std::fs::create_dir_all(dir.join("user")).unwrap();
    dir
}

pub fn kernel(dir: &Path, wat: &str) -> Kernel {
    let wasm = dir.join("r.wasm");
    std::fs::write(&wasm, wat::parse_str(wat).unwrap()).unwrap();
    Kernel::start(&wasm, &dir.join("operator"), &dir.join("user")).unwrap()
}

/// Nest `levels` directories under `user/` one descriptor-relative step at a
/// time, because the resulting path is longer than the host's single-syscall
/// string limit and only a component walk can reach it.
pub fn descend(base: &Path, levels: usize) -> OwnedFd {
    let start = CString::new(base.join("user").to_str().unwrap()).unwrap();
    let name = CString::new("d").unwrap();
    let mut cur = unsafe { libc::open(start.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY) };
    assert!(cur >= 0, "open user root");
    for _ in 0..levels {
        assert_eq!(unsafe { libc::mkdirat(cur, name.as_ptr(), 0o777) }, 0);
        let next = unsafe { libc::openat(cur, name.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY) };
        assert!(next >= 0, "openat child");
        unsafe { libc::close(cur) };
        cur = next;
    }
    unsafe { OwnedFd::from_raw_fd(cur) }
}

/// `user/` plus `levels` directory components, ending on the deepest one.
pub fn path_bytes(levels: usize) -> Vec<u8> {
    let mut path = b"user/".to_vec();
    for i in 0..levels {
        path.extend_from_slice(if i + 1 == levels { b"d" } else { b"d/" });
    }
    path
}
