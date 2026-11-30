use std::fs;

fn run(wat: &str, tag: &str) -> Vec<u8> {
    let p = std::env::temp_dir().join(format!("rnd-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(p.join("operator")).unwrap();
    fs::create_dir_all(p.join("user")).unwrap();
    fs::write(p.join("r.wasm"), wat::parse_str(wat).unwrap()).unwrap();
    let k = crate::boot::Kernel::start(&p.join("r.wasm"), &p.join("operator"), &p.join("user"))
        .unwrap();
    let out = k.invoke(&[]).unwrap();
    let _ = fs::remove_dir_all(&p);
    out
}

const MEM: &str = r#"(module
 (import "skrynia_v3_1" "secure_random_bits" (func $r (param i64 i64) (result i32)))
 (import "skrynia_v3_1" "write1" (func $w (param i32 i32) (result i32)))
 (memory (export "memory") 1)
 (data (i32.const 8) "Z") (data (i32.const 15) "S") (data (i32.const 17) "S") (data (i32.const 31) "S") (data (i32.const 34) "S")
 (func (export "skrynia_main") (param $i i32)(param $o i32)(result i32)
  (drop(call $w(local.get $o)(i32.and(call $r(i64.const -2)(i64.const 1000000000))(i32.const 255))))
  (drop(call $w(local.get $o)(i32.and(call $r(i64.const 65535)(i64.const 1000000000))(i32.const 255))))
  (drop(call $w(local.get $o)(i32.load8_u(i32.const 8))))
  (drop(call $w(local.get $o)(i32.and(call $r(i64.const 65536)(i64.const 0))(i32.const 255))))
  (drop(call $w(local.get $o)(i32.and(call $r(i64.const 16)(i64.const 1))(i32.const 255))))
  (drop(call $w(local.get $o)(i32.load8_u(i32.const 16))))
  (drop(call $w(local.get $o)(i32.and(call $r(i64.const 32)(i64.const 9))(i32.const 255))))
  (drop(call $w(local.get $o)(i32.load8_u(i32.const 33))))
  (drop(call $w(local.get $o)(i32.load8_u(i32.const 15)))) (drop(call $w(local.get $o)(i32.load8_u(i32.const 17))))
  (drop(call $w(local.get $o)(i32.load8_u(i32.const 31)))) (drop(call $w(local.get $o)(i32.load8_u(i32.const 34))))
  (i32.const 0)))"#;

const NOMEM: &str = r#"(module
 (import "skrynia_v3_1" "secure_random_bits" (func $r (param i64 i64) (result i32)))
 (import "skrynia_v3_1" "write1" (func $w (param i32 i32) (result i32)))
 (func (export "skrynia_main") (param $i i32)(param $o i32)(result i32)
  (drop(call $w(local.get $o)(i32.and(call $r(i64.const 0)(i64.const 1000000000))(i32.const 255))))
  (drop(call $w(local.get $o)(i32.and(call $r(i64.const 0)(i64.const 0))(i32.const 255))))
  (i32.const 0)))"#;

#[test]
fn random_preflight_precedence_mask_and_zero_length() {
    let out = run(MEM, "mem");
    assert_eq!((out[0] as i8, out[1] as i8), (-6, -7), "overflow/range");
    assert_eq!((out[2], out[3]), (b'Z', 0), "sentinel/zero-len");
    assert_eq!((out[4], out[5] & 0xfe), (0, 0), "1-bit ok/mask");
    assert_eq!((out[6], out[7] & 0xfe), (0, 0), "9-bit ok/mask");
    assert_eq!(&out[8..12], b"SSSS", "neighbor sentinels untouched");
}

#[test]
fn random_missing_memory_precedes_size_check() {
    assert_eq!(run(NOMEM, "no-mem"), vec![253, 253], "missing memory -3");
}
