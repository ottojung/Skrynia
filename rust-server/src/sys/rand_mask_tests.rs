use crate::sys::rand::mask_unused_bits;

#[test]
fn mask_unused_bits_preserves_prefix() {
    for (bits, len) in [(1u64, 1), (7, 1), (9, 2), (17, 3)] {
        let mut b = vec![0xffu8; len];
        mask_unused_bits(&mut b, bits);
        let rem = (bits % 8) as u8;
        let mask = (1u8 << rem) - 1;
        for byte in &b[..len - 1] {
            assert_eq!(*byte, 0xff, "prefix unchanged for {bits}");
        }
        assert_eq!(b[len - 1] & !mask, 0, "high bits cleared for {bits}");
    }
}
