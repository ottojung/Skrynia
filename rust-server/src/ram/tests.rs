use super::{
    Ram,
    pages::{Pages, SIZE},
};
mod bulk;
mod bulk_atomic;
mod bulk_cas;
mod bulk_resize;
mod byte_bulk;
mod cas;
mod resize_edges_a;
mod resize_edges_b;
mod resize_guard;
mod scalar_resize;

#[test]
fn truncate_grows_zeroes_and_shrinks() {
    let r = Ram::new();
    r.truncate(4, 4).unwrap();
    r.write_byte(2, 0x7f).unwrap();
    assert_eq!(r.read_byte(2).unwrap(), 0x7f);
    r.truncate(8, 8).unwrap();
    assert_eq!(r.read_byte(2).unwrap(), 0x7f);
    assert_eq!(r.read_byte(7).unwrap(), 0);
    r.truncate(3, 3).unwrap();
    assert_eq!(r.len(), 3);
    assert!(r.read_byte(3).is_err());
    r.truncate(8, 8).unwrap();
    assert_eq!(r.read_byte(3).unwrap(), 0);
}

#[test]
fn growth_installs_backing_before_access() {
    let r = Ram::new();
    assert_eq!(r.len(), 0);
    let count = 67;
    let end = ((count - 1) * SIZE + 1) as i64;
    r.truncate(end, -1).unwrap();
    for index in 0..count {
        let pages = r.pages.shard(index).read().unwrap();
        assert_eq!(pages[Pages::slot(index)].len(), SIZE as usize);
    }
    assert_eq!(r.read_byte((count - 1) * SIZE), Ok(0));
    assert_eq!(r.write_byte((count - 1) * SIZE, 0x4d), Ok(()));
    assert_eq!(r.read_byte((count - 1) * SIZE), Ok(0x4d));
}
