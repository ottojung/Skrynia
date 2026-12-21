use libskrynia::ram::Ram;
use std::os::unix::fs::PermissionsExt;

#[test]
fn named_backing_uses_no_discretionary_mode_hardening() {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let umask = status
        .lines()
        .find(|l| l.starts_with("Umask:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    let umask = u32::from_str_radix(umask, 8).unwrap();
    let dir = std::path::PathBuf::from(format!("/dev/shm/skrynia-ram-mode-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let _ram = Ram::create_named(&dir).unwrap();
    let mode = std::fs::metadata(dir.join("ram"))
        .unwrap()
        .permissions()
        .mode();
    std::fs::remove_file(dir.join("ram")).unwrap();
    std::fs::remove_dir(&dir).unwrap();
    assert_eq!(mode & 0o777, 0o666 & !umask);
}
