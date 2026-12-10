use libskrynia::fs::{self, disk::DiskMode};
#[test]
fn mutating_open_without_access_is_rejected_without_mutation() {
    let (dir, k) = super::setup::setup("skrynia-fs-unusable-mode");
    let s = k.fs();
    let mut fds = fs::table::Table::new();
    std::fs::write(dir.join("user/f"), b"abc").unwrap();
    let bad = |create, exclusive, truncate| DiskMode {
        read: false,
        write: false,
        create,
        exclusive,
        truncate,
    };
    for mode in [
        bad(false, false, true),
        bad(true, false, false),
        bad(true, true, false),
        bad(false, true, false),
    ] {
        assert_eq!(
            s.open_disk(None, &mut fds, b"user/f", mode).err(),
            Some("invalid")
        );
        assert_eq!(std::fs::read(dir.join("user/f")).unwrap(), b"abc");
    }
    assert_eq!(
        s.open_disk(None, &mut fds, b"user/new", bad(true, false, false))
            .err(),
        Some("invalid")
    );
    assert!(!dir.join("user/new").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}
