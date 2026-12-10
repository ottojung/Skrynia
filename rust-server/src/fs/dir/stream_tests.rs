use super::stream::Stream;
use std::{
    fs,
    os::{fd::OwnedFd, unix::ffi::OsStrExt},
};
#[test]
fn non_utf8_entries_are_preserved_between_valid_entries() {
    let path = std::env::temp_dir().join(format!("skrynia-v3-dir-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    fs::write(path.join("a"), b"").unwrap();
    let invalid = std::ffi::OsStr::from_bytes(b"\xff");
    fs::write(path.join(invalid), b"").unwrap();
    fs::write(path.join("b"), b"").unwrap();
    let fd = OwnedFd::from(fs::File::open(&path).unwrap());
    let mut entry = super::Entry {
        stream: Stream::open(&fd).unwrap(),
        pending: None,
        fd,
    };
    let mut seen = Vec::new();
    loop {
        let mut buf = [0u8; 8];
        match super::next_entry(&mut entry, &mut buf).unwrap() {
            super::Next::Name(n) => seen.push(buf[..n].to_vec()),
            super::Next::End => break,
            super::Next::Small => panic!("unexpected small buffer"),
        }
    }
    seen.sort();
    assert_eq!(seen, vec![b"a".to_vec(), b"b".to_vec(), b"\xff".to_vec()]);
    drop(entry);
    fs::remove_dir_all(path).unwrap();
}

#[test]
fn eof_is_not_a_stale_errno_failure() {
    let path = std::env::temp_dir().join(format!("skrynia-v3-dir-eof-{}", std::process::id()));
    std::fs::create_dir(&path).unwrap();
    let fd = std::os::fd::OwnedFd::from(std::fs::File::open(&path).unwrap());
    let mut it = Stream::open(&fd).unwrap();
    unsafe { *libc::__errno_location() = libc::ENOENT };
    assert!(matches!(it.next(), Ok(None)));
    drop(it);
    std::fs::remove_dir_all(&path).unwrap();
}
