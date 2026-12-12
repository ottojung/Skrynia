mod open;
mod race;
mod writes;
use super::setup;
use libskrynia::fs::{disk::DiskMode, table::Table};

#[test]
fn both_descriptor_types_clamp_with_the_same_rules() {
    let (dir, k) = setup("bounded-truncate-modes");
    let fs = k.fs();
    let mut fds = Table::new();
    let disk = fs
        .open_disk(None, &mut fds, b"user/data", DiskMode::read_write())
        .unwrap();
    let ram = fs.open_ram(&mut fds).unwrap();
    let reader = fs
        .open_disk(None, &mut fds, b"user/data", DiskMode::read_only())
        .unwrap();
    for fd in [disk, ram] {
        fs.truncate_fd(&mut fds, fd, -1, 2).unwrap();
        assert_eq!(fs.read1(&mut fds, fd), Ok(None));
        fs.truncate_fd(&mut fds, fd, 6, 9).unwrap();
        let mut bytes = [0xFF; 10];
        assert_eq!(fs.read(&mut fds, fd, &mut bytes), Ok(6));
        assert_eq!(bytes[..6], [0; 6]);
        fs.seek_rel(&mut fds, fd, -6).unwrap();
        fs.write1(&mut fds, fd, b'x').unwrap();
        for (min, max) in [(1, -1), (2, 7), (-1, -1), (-1, 6)] {
            fs.truncate_fd(&mut fds, fd, min, max).unwrap();
        }
        for (min, max) in [(-2, -1), (-1, -2), (7, 5)] {
            assert_eq!(fs.truncate_fd(&mut fds, fd, min, max), Err("invalid"));
        }
        fs.seek_rel(&mut fds, fd, -1).unwrap();
        assert_eq!(fs.read(&mut fds, fd, &mut bytes), Ok(6));
        assert_eq!(bytes[0], b'x');
        fs.truncate_fd(&mut fds, fd, -1, 3).unwrap();
        fs.seek_rel(&mut fds, fd, -6).unwrap();
        assert_eq!(fs.read(&mut fds, fd, &mut bytes), Ok(3));
        fs.truncate_fd(&mut fds, fd, 4, 4).unwrap();
        assert_eq!(fs.read1(&mut fds, fd), Ok(Some(0)));
        assert_eq!(fs.read1(&mut fds, fd), Ok(None));
    }
    assert_eq!(fs.truncate_fd(&mut fds, reader, -1, -1), Err("perm"));
    fs.close(&mut fds, reader).unwrap();
    assert_eq!(fs.truncate_fd(&mut fds, reader, -1, -1), Err("badfd"));
    std::fs::remove_dir_all(dir).unwrap();
}
