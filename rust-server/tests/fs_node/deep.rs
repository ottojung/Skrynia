use super::{LEVELS, descend, dirs, kernel, path_bytes};
use libskrynia::fs::disk::DiskMode;
use libskrynia::fs::{self, table::Table};

// The host, not the kernel, decides how deep a descriptor-relative walk may
// go: every component stays inside NAME_MAX while the whole path passes the
// removed 4096-byte relative-path bound, and ordinary I/O still works.
#[test]
fn disk_paths_past_the_removed_bound_resolve_component_by_component() {
    let dir = dirs("skrynia-fs-deep");
    let deepest = descend(&dir, LEVELS);
    let mut path = path_bytes(LEVELS);
    path.extend_from_slice(b"/leaf");
    assert!(path.len() > 4096);
    let k = kernel(&dir, include_str!("../../test-fixtures/root_stub.wat"));
    let s = k.fs();
    let mut fds = Table::new();
    let u = Some(fs::RootKind::User);
    let fd = s
        .open_disk(u, &mut fds, &path, DiskMode::create_new_rw())
        .unwrap();
    assert_eq!(s.write(&mut fds, fd, b"deep").unwrap(), 4);
    s.close(&mut fds, fd).unwrap();
    let again = s
        .open_disk(u, &mut fds, &path, DiskMode::read_only())
        .unwrap();
    let mut out = [0u8; 4];
    assert_eq!(s.read(&mut fds, again, &mut out).unwrap(), 4);
    assert_eq!(&out, b"deep");
    s.close(&mut fds, again).unwrap();
    assert!(s.exists(u, &path).unwrap());
    drop(deepest);
    let _ = std::fs::remove_dir_all(&dir);
}
