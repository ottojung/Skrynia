#[cfg(target_os = "linux")]
#[test]
fn host_cross_device_rename_is_not_emulated() {
    use libskrynia::fs::{Fs, root::Root};
    use std::{fs, os::unix::fs::MetadataExt, sync::Arc};
    let id = format!("skrynia-exdev-{}", rand::random::<u64>());
    let old = std::env::temp_dir().join(&id);
    let new = std::path::Path::new("/dev/shm").join(&id);
    fs::create_dir(&old).unwrap();
    if fs::create_dir(&new).is_err() {
        fs::remove_dir(&old).unwrap();
        return; // This host does not expose a writable second filesystem.
    }
    if fs::metadata(&old).unwrap().dev() != fs::metadata(&new).unwrap().dev() {
        fs::write(old.join("entry"), b"atomic").unwrap();
        let machine = Fs::new(
            Arc::new(Root::open(&old).unwrap()),
            Arc::new(Root::open(&new).unwrap()),
            Arc::new(libskrynia::ram::Ram::new()),
        );
        assert_eq!(
            machine.rename(None, b"operator/entry", b"user/entry"),
            Err("unsupported")
        );
        assert_eq!(fs::read(old.join("entry")).unwrap(), b"atomic");
        assert!(!new.join("entry").exists());
    }
    fs::remove_dir_all(old).unwrap();
    fs::remove_dir_all(new).unwrap();
}
