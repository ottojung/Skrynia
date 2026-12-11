//! A large valid random request is limited only by memory preflight.
use std::fs;

// memory64 guest: 1026 pages = 67,239,936 bytes. The request fills 64 MiB + 1
// bytes from offset 0; the following byte stays a sentinel.
const LARGE: &str = r#"(module
 (import "skrynia_v3_2" "secure_random_bits" (func $r (param i64 i64) (result i32)))
 (import "skrynia_v3_2" "write1" (func $w (param i32 i32) (result i32)))
 (memory i64 1026)
 (export "memory" (memory 0))
 (data (i64.const 67108865) "Z")
 (func (export "skrynia_main") (param $i i32) (param $o i32) (result i32)
  (drop (call $w (local.get $o) (i32.and (call $r (i64.const 0) (i64.const 536870920)) (i32.const 255))))
  (drop (call $w (local.get $o) (i32.load8_u (i64.const 67108865))))
  (i32.const 0)))"#;

#[test]
fn random_large_buffer_is_not_policy_capped() {
    let p = std::env::temp_dir().join(format!("rnd-large-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(p.join("operator")).unwrap();
    fs::create_dir_all(p.join("user")).unwrap();
    fs::write(p.join("r.wasm"), wat::parse_str(LARGE).unwrap()).unwrap();
    let k = crate::boot::Kernel::start(&p.join("r.wasm"), &p.join("operator"), &p.join("user"))
        .unwrap();
    let out = k.invoke(&[]).unwrap();
    let _ = fs::remove_dir_all(&p);
    assert_eq!(
        out,
        vec![0, b'Z'],
        "large request succeeds and stays in bounds"
    );
}
