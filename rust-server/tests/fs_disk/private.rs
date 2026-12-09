use std::{fs as stdfs, os::unix::fs::PermissionsExt};
#[test]
fn created_file_mode_defers_to_host_umask() {
    let (dir, k) = super::setup::setup("skrynia-fs-created-mode");
    let mut fds = libskrynia::fs::table::Table::new();
    let fd = k
        .fs()
        .open_disk(
            None,
            &mut fds,
            b"user/created",
            libskrynia::fs::disk::DiskMode::create_new_rw(),
        )
        .unwrap();
    k.fs().close(&mut fds, fd).unwrap();
    // No kernel protection policy: the creation mode is 0o666 filtered
    // by the host process umask, exactly as in ordinary POSIX open.
    let saved = unsafe { libc::umask(0) };
    unsafe { libc::umask(saved) };
    let mode = stdfs::metadata(dir.join("user/created"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o666 & !saved & 0o777);
    stdfs::remove_dir_all(&dir).unwrap();
}
