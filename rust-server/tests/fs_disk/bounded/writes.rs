use super::{DiskMode, Table, setup};
use std::sync::Barrier;
use std::thread;

#[test]
fn growing_disk_writes_cannot_be_undone_by_a_smaller_minimum() {
    let (dir, k) = setup("bounded-truncate-disk-writes");
    let fs = k.fs();
    let mut left = Table::new();
    let a = fs
        .open_disk(None, &mut left, b"user/data", DiskMode::read_write())
        .unwrap();
    let start = Barrier::new(2);
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut local = Table::new();
            let fd = fs
                .open_disk(None, &mut local, b"user/data", DiskMode::read_write())
                .unwrap();
            for bulk in [false, true] {
                start.wait();
                fs.seek_rel(&mut local, fd, 4096).unwrap();
                start.wait();
                start.wait();
                if bulk {
                    assert_eq!(fs.write(&mut local, fd, b"X"), Ok(1));
                } else {
                    assert_eq!(fs.write1(&mut local, fd, b'X'), Ok(()));
                }
                start.wait();
                fs.seek_rel(&mut local, fd, -4097).unwrap();
            }
        });
        for _ in 0..2 {
            fs.truncate_fd(&mut left, a, 4096, 4096).unwrap();
            start.wait();
            start.wait();
            fs.truncate_fd(&mut left, a, 0, 0).unwrap();
            start.wait();
            fs.truncate_fd(&mut left, a, 128, -1).unwrap();
            start.wait();
            assert_eq!(
                std::fs::metadata(dir.join("user/data")).unwrap().len(),
                4097
            );
        }
    });
    std::fs::remove_dir_all(dir).unwrap();
}
