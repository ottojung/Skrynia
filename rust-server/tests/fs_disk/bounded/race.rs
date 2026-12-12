use super::{DiskMode, Table, setup};
use std::sync::Barrier;
use std::thread;

#[test]
fn concurrent_minimums_never_shrink_the_larger_allocation() {
    let (dir, k) = setup("bounded-truncate-aliases");
    let fs = k.fs();
    let mut left = Table::new();
    let a = fs
        .open_disk(None, &mut left, b"user/data", DiskMode::read_write())
        .unwrap();
    std::fs::hard_link(dir.join("user/data"), dir.join("operator/alias")).unwrap();
    let ar = fs.open_ram(&mut left).unwrap();
    let start = Barrier::new(2);
    thread::scope(|scope| {
        scope.spawn(|| {
            let mut right = Table::new();
            let b = fs
                .open_disk(None, &mut right, b"operator/alias", DiskMode::read_write())
                .unwrap();
            let br = fs.open_ram(&mut right).unwrap();
            for _ in 0..16 {
                start.wait();
                fs.truncate_fd(&mut right, b, 1024, -1).unwrap();
                fs.truncate_fd(&mut right, br, 1024, -1).unwrap();
                start.wait();
            }
        });
        for _ in 0..16 {
            fs.truncate_fd(&mut left, a, 0, 0).unwrap();
            fs.truncate_fd(&mut left, ar, 0, 0).unwrap();
            start.wait();
            fs.truncate_fd(&mut left, a, 2048, -1).unwrap();
            fs.truncate_fd(&mut left, ar, 2048, -1).unwrap();
            start.wait();
            assert_eq!(
                std::fs::metadata(dir.join("operator/alias")).unwrap().len(),
                2048
            );
            assert_eq!(k.ram().len(), 2048);
        }
    });
    std::fs::remove_dir_all(dir).unwrap();
}
