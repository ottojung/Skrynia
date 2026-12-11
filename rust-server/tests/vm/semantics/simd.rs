#[test]
fn simd_lanes_are_available_to_guests() {
    let out = super::run(
        "simd",
        "",
        r#"(i64.store (i32.const 128)
(i64.extend_i32_u
(i32x4.extract_lane 2 (v128.const i32x4 1 2 3 4))))"#,
    )
    .unwrap();
    assert_eq!(out, 3u64.to_le_bytes());
}
