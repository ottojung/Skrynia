use super::{DiskMode, Table, setup};

#[test]
fn read_only_guest_open_can_truncate_the_same_file() {
    let (dir, k) = setup("bounded-truncate-at-open");
    let fs = k.fs();
    let mut fds = Table::new();
    let original = fs
        .open_disk(None, &mut fds, b"user/data", DiskMode::read_write())
        .unwrap();
    fs.write1(&mut fds, original, b'o').unwrap();
    std::fs::hard_link(dir.join("user/data"), dir.join("operator/alias")).unwrap();
    let mode = DiskMode {
        truncate: true,
        ..DiskMode::read_only()
    };
    let reader = fs
        .open_disk(None, &mut fds, b"operator/alias", mode)
        .unwrap();
    assert_eq!(fs.read1(&mut fds, reader), Ok(None));
    assert_eq!(fs.write1(&mut fds, reader, b'x'), Err("perm"));
    assert_eq!(std::fs::metadata(dir.join("user/data")).unwrap().len(), 0);
    assert_eq!(fs.seek_rel(&mut fds, original, 0), Ok(1));
    std::fs::remove_dir_all(dir).unwrap();
}
