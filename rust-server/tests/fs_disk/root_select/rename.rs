use super::support::start_at;

#[test]
fn private_path_preflight_and_qualified_rename() {
    let dir = std::env::temp_dir().join(format!("abi32-rename-{}", rand::random::<u64>()));
    std::fs::create_dir_all(dir.join("operator")).unwrap();
    std::fs::create_dir_all(dir.join("user")).unwrap();
    std::fs::write(dir.join("operator/private"), b"private").unwrap();
    let guest = r#"(module
        (import "skrynia_v3_2" "rename" (func $rn (param i64 i64 i64 i64) (result i32)))
        (import "skrynia_v3_2" "exists" (func $ex (param i64 i64) (result i32)))
        (memory (export "memory") 1)
        (data (i32.const 0) "operator/private")
        (data (i32.const 32) "user/private")
        (func (export "skrynia_main") (param i32 i32) (result i32)
            (if (i32.ne (call $rn (i64.const 0) (i64.const 16) (i64.const 65535) (i64.const 2)) (i32.const -7)) (then unreachable))
            (if (i32.ne (call $rn (i64.const 0) (i64.const 16) (i64.const 32) (i64.const 4)) (i32.const -3)) (then unreachable))
            (if (i32.ne (call $rn (i64.const 0) (i64.const 16) (i64.const 32) (i64.const 12)) (i32.const 0)) (then unreachable))
            (if (i32.ne (call $ex (i64.const 0) (i64.const 4106)) (i32.const -3)) (then unreachable))
            (if (i32.ne (call $ex (i64.const 65000) (i64.const 4106)) (i32.const -7)) (then unreachable))
            (i32.const 0)))"#;
    let k = start_at(&dir, guest);
    k.invoke(&[]).unwrap();
    assert!(!dir.join("operator/private").exists());
    assert_eq!(std::fs::read(dir.join("user/private")).unwrap(), b"private");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn qualified_rename_uses_both_host_roots() {
    let (dir, k) = super::support::setup("cross-root-rename");
    let s = k.fs();
    std::fs::write(dir.join("operator/entry"), b"bytes").unwrap();
    // A native caller's explicit root argument must still match its operands.
    assert!(
        s.rename(
            Some(libskrynia::fs::RootKind::Operator),
            b"operator/entry",
            b"user/entry"
        )
        .is_err()
    );
    assert!(dir.join("operator/entry").exists());
    s.rename(None, b"operator/entry", b"user/entry").unwrap();
    assert!(!dir.join("operator/entry").exists());
    assert_eq!(std::fs::read(dir.join("user/entry")).unwrap(), b"bytes");
    s.rename(None, b"user/entry", b"operator/entry").unwrap();
    assert!(!dir.join("user/entry").exists());
    assert_eq!(std::fs::read(dir.join("operator/entry")).unwrap(), b"bytes");
    std::fs::remove_dir_all(dir).unwrap();
}
