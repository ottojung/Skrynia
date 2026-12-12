use super::{Pages, Ram, SIZE};

#[test]
fn failed_growth_preserves_length_data_and_page_count() {
    let r = Ram::new();
    let old = 64 * SIZE;
    r.truncate(old).unwrap();
    r.write_byte(0, 0x5a).unwrap();
    let mut attempts = 0;
    let failure = r.truncate_with(old + 2 * SIZE, || {
        attempts += 1;
        assert_eq!(r.len(), old);
        assert_eq!(r.read_byte(old), Err("oob"));
        if attempts == 2 {
            return Err("nospace");
        }
        Pages::allocate()
    });
    assert_eq!(failure, Err("nospace"));
    let status = crate::boot::vm::host::memory::map_fs(failure.unwrap_err());
    assert_eq!(status, -5);
    assert_eq!(r.pages.shard(64).read().unwrap().len(), 1);
    assert_eq!(r.len(), old);
    assert_eq!(r.read_byte(0), Ok(0x5a));
    r.truncate(old + 2 * SIZE).unwrap();
    assert_eq!(r.read_byte(old), Ok(0));
}

#[test]
fn scalar_ops_error_on_removed_range_after_shrink() {
    let r = Ram::new();
    r.truncate(100).unwrap();
    r.write_byte(50, 5).unwrap();
    r.truncate(10).unwrap();
    assert!(r.read_byte(50).is_err());
    assert!(r.write_byte(50, 1).is_err());
    assert!(r.cas1(50, 0, 1).is_err());
}

#[test]
fn oversize_truncate_is_range_error_without_mutation() {
    let r = Ram::new();
    r.truncate(4).unwrap();
    r.write_byte(1, 7).unwrap();
    let e = r.truncate(u64::MAX).unwrap_err();
    assert_eq!(
        crate::boot::vm::host::memory::map_fs(e),
        crate::boot::vm::host::memory::E_RANGE
    );
    assert_eq!(r.len(), 4);
    assert_eq!(r.read_byte(1).unwrap(), 7);
}
