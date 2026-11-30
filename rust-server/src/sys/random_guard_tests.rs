//! Deterministic boundary proof for the post-preflight host scratch guard.
use std::fs;

// memory64 guest: 1026 pages = 67,239,936 bytes (> 64 MiB). A request of
// ceil(bits/8) = 64 MiB + 1 passes memory::buffer() preflight but exceeds
// MAX_IO, so the host-safety guard must return -7 (249 via write1).
const GUARD: &str = r#"(module
 (import "skrynia_v3_1" "secure_random_bits" (func $r (param i64 i64) (result i32)))
 (import "skrynia_v3_1" "write1" (func $w (param i32 i32) (result i32)))
 (memory i64 1026)
 (export "memory" (memory 0))
 (func (export "skrynia_main") (param $i i32) (param $o i32) (result i32)
  (drop (call $w (local.get $o) (i32.and (call $r (i64.const 0) (i64.const 536870920)) (i32.const 255))))
  (i32.const 0)))"#;

#[test]
fn random_scratch_guard_rejects_over_64mib_buffer() {
    let p = std::env::temp_dir().join(format!("rnd-guard-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(p.join("operator")).unwrap();
    fs::create_dir_all(p.join("user")).unwrap();
    fs::write(p.join("r.wasm"), wat::parse_str(GUARD).unwrap()).unwrap();
    let k = crate::boot::Kernel::start(&p.join("r.wasm"), &p.join("operator"), &p.join("user"))
        .unwrap();
    let out = k.invoke(&[]).unwrap();
    let _ = fs::remove_dir_all(&p);
    assert_eq!(
        out,
        vec![249],
        "post-preflight host scratch guard returns -7"
    );
}
