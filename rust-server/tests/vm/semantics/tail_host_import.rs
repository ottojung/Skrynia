#[test]
fn tail_called_host_import_delivers_its_result() {
    // $emit ends in return_call, so the host import's return value must
    // come back through a frame that has already been replaced.
    let out = super::run(
        "tail-host-import",
        r#"(func $emit (param $fd i32) (result i32)
(return_call $sk_write1_0 (local.get $fd) (i32.const 84)))"#,
        r#"(drop (call $emit (local.get $out)))
(i64.store (i32.const 128) (i64.const 0))"#,
    )
    .unwrap();
    assert_eq!(out, [b'T', 0, 0, 0, 0, 0, 0, 0, 0]);
}
