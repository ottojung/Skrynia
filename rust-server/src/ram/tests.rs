use super::Ram;
mod bulk;
mod bulk_atomic;
mod bulk_cas;
mod bulk_resize;
mod cas;
mod resize_edges_a;
mod resize_edges_b;
mod resize_guard;
mod scalar_resize;

#[test]
fn truncate_grows_zeroes_and_shrinks() {
    let r = Ram::new();
    r.truncate(4).unwrap();
    r.write_byte(2, 0x7f).unwrap();
    assert_eq!(r.read_byte(2).unwrap(), 0x7f);
    r.truncate(8).unwrap();
    assert_eq!(r.read_byte(2).unwrap(), 0x7f);
    assert_eq!(r.read_byte(7).unwrap(), 0);
    r.truncate(3).unwrap();
    assert_eq!(r.len(), 3);
    assert!(r.read_byte(3).is_err());
    r.truncate(8).unwrap();
    assert_eq!(r.read_byte(3).unwrap(), 0);
    assert!(r.truncate(super::MAX_RAM_BYTES + 1).is_err());
}

#[test]
fn sparse_ram_supports_offsets_beyond_four_gib() {
    let r = Ram::new();
    let at = 5u64 << 30;
    r.truncate(at + 2).unwrap();
    assert_eq!(r.read_byte(at).unwrap(), 0);
    assert_eq!(r.cas1(at, 0, 73).unwrap(), 0);
    assert_eq!(r.read_byte(at).unwrap(), 73);
    r.truncate(at).unwrap();
    r.truncate(at + 2).unwrap();
    assert_eq!(r.read_byte(at).unwrap(), 0);
}

#[test]
fn bulk_and_byte_access_agree() {
    let r = Ram::new();
    let n = 8192usize;
    r.truncate(n as u64).unwrap();
    for i in 0..n {
        r.write_byte(i as u64, (i % 251) as u8).unwrap();
    }
    let mut dst = vec![0u8; n];
    assert_eq!(r.read(0, &mut dst), Ok(n));
    for (i, b) in dst.iter().enumerate() {
        assert_eq!(*b, (i % 251) as u8);
    }
    let src: Vec<u8> = (0..n).map(|i| (255 - (i % 251)) as u8).collect();
    assert_eq!(r.write(0, &src), Ok(n));
    for (i, want) in src.iter().enumerate() {
        assert_eq!(r.read_byte(i as u64).unwrap(), *want);
    }
}
