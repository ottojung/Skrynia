use super::Ram;

#[test]
fn bulk_and_byte_access_agree() {
    let r = Ram::new();
    let n = 8192usize;
    r.truncate(n as i64, n as i64).unwrap();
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
