use super::Ram;
use std::process::Command;

mod directory;
mod drain;
mod noop;
use directory::Directory;

#[test]
fn child_attachment() {
    let Some(dir) = std::env::var_os("SKRYNIA_TEST_RAM_CHILD") else {
        return;
    };
    let ram = Ram::attach(std::path::Path::new(&dir)).unwrap();
    assert_eq!(ram.read_byte(12), Ok(42));
    assert_eq!(ram.cas1(12, 42, 71), Ok(42));
    ram.write(13, b"shared").unwrap();
}

#[test]
fn separate_process_and_restart() {
    let dir = Directory::new();
    let owner = Ram::create_named(&dir.0).unwrap();
    assert!(Ram::create_named(&dir.0).is_err());
    owner.truncate(4096, 4096).unwrap();
    owner.write_byte(12, 42).unwrap();
    let attached = Ram::attach(&dir.0).unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "ram::retained::named::child_attachment"])
        .env("SKRYNIA_TEST_RAM_CHILD", &dir.0)
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(owner.read_byte(12), Ok(71));
    let mut data = [0; 6];
    owner.read(13, &mut data).unwrap();
    assert_eq!(&data, b"shared");
    drop(owner);
    assert!(Ram::attach(&dir.0).is_err());
    let new = Ram::create_named(&dir.0).unwrap();
    new.truncate(4096, 4096).unwrap();
    assert!(attached.write_byte(12, 99).is_err());
    assert_eq!(new.read_byte(12), Ok(0));
}
