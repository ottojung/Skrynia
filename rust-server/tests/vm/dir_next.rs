use std::fs;

fn invoke(tag: &str, name: &str, root: &str) -> Vec<u8> {
    let dir = std::env::temp_dir().join(format!(
        "v3-next-{tag}-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    fs::create_dir_all(dir.join("user/d")).unwrap();
    fs::create_dir_all(dir.join("operator")).unwrap();
    fs::write(dir.join("user/d").join(name), b"x").unwrap();
    let wrapped = super::adapter::adapt(root);
    fs::write(dir.join("r.wasm"), wat::parse_str(wrapped).unwrap()).unwrap();
    let k = libskrynia::boot::Kernel::start(
        &dir.join("r.wasm"),
        &dir.join("operator"),
        &dir.join("user"),
    )
    .unwrap();
    let out = k.invoke(b"").unwrap();
    let _ = fs::remove_dir_all(&dir);
    out
}

#[test]
fn next_entry_reads_long_name() {
    let root = r#"(module(import "skrynia_v3_3" "open_directory"(func $od(param i64 i64)(result i32)))(import "skrynia_v3_3" "next_entry"(func $ne(param i32 i64 i64)(result i32)))(import "skrynia_v3_3" "close"(func $cl(param i32)(result i32)))(memory(export "memory") 2)(data(i32.const 0) "user/d")(func(export "skrynia_main")(param i32 i32 i32 i32)(result i32)(local $d i32)(local $n i32)(local.set $d (call $od (i64.const 0)(i64.const 6)))(local.set $n (call $ne (local.get $d)(i64.const 256)(i64.const 8192)))(drop (call $cl (local.get $d)))(i32.store8 (local.get 2) (i32.eq (local.get $n)(i32.const 255)))(i32.const 1)))"#;
    assert_eq!(invoke("long", &"a".repeat(255), root), vec![1]);
}

#[test]
fn next_entry_small_buffer_is_bounds_error_and_keeps_entry() {
    // A capacity below the host name length is the ABI bounds error, and it
    // must not consume the entry: the same call with a larger buffer returns it.
    let root = r#"(module(import "skrynia_v3_3" "open_directory"(func $od(param i64 i64)(result i32)))(import "skrynia_v3_3" "next_entry"(func $ne(param i32 i64 i64)(result i32)))(import "skrynia_v3_3" "close"(func $cl(param i32)(result i32)))(memory(export "memory") 2)(data(i32.const 0) "user/d")(func(export "skrynia_main")(param i32 i32 i32 i32)(result i32)(local $d i32)(local.set $d (call $od (i64.const 0)(i64.const 6)))(i32.store8 (local.get 2) (i32.eq (call $ne (local.get $d)(i64.const 256)(i64.const 8))(i32.const -7)))(i32.store8 (i32.add (local.get 2)(i32.const 1)) (i32.eq (call $ne (local.get $d)(i64.const 256)(i64.const 512))(i32.const 255)))(i32.store8 (i32.add (local.get 2)(i32.const 2)) (i32.load8_u (i32.const 256)))(drop (call $cl (local.get $d)))(i32.const 3)))"#;
    assert_eq!(invoke("small", &"b".repeat(255), root), vec![1, 1, b'b']);
}
