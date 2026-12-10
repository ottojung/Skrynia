#[test]
fn every_instance_handle_group_resolves_through_its_aggregate_address() {
    let wat = r#"(module
      (memory $m0 1) (memory $m1 1)
      (global $g0 (mut i32) (i32.const 10))
      (global $g1 (mut i64) (i64.const 20))
      (table $t0 2 funcref) (table $t1 2 funcref)
      (func $f0 (result i32) (i32.const 1))
      (func $f1 (result i32) (i32.const 2))
      (elem $e0 func $f0 $f1) (data $d0 "abc")
      (func (export "skrynia_main") (param i32 i32) (result i32)
        (i32.store $m0 (i32.const 0) (i32.const 111))
        (i32.store $m1 (i32.const 0) (i32.const 222))
        (if (i32.ne (i32.load $m0 (i32.const 0)) (i32.const 111)) (then unreachable))
        (if (i32.ne (i32.load $m1 (i32.const 0)) (i32.const 222)) (then unreachable))
        (if (i32.ne (memory.size $m0) (i32.const 1)) (then unreachable))
        (if (i32.ne (memory.size $m1) (i32.const 1)) (then unreachable))
        (global.set $g0 (i32.const 11)) (global.set $g1 (i64.const 21))
        (if (i32.ne (global.get $g0) (i32.const 11)) (then unreachable))
        (if (i64.ne (global.get $g1) (i64.const 21)) (then unreachable))
        (table.init $t0 $e0 (i32.const 0) (i32.const 0) (i32.const 2))
        (if (i32.ne (call_indirect (result i32) (i32.const 0)) (i32.const 1)) (then unreachable))
        (if (i32.ne (call_indirect (result i32) (i32.const 1)) (i32.const 2)) (then unreachable))
        (table.set $t1 (i32.const 0) (ref.func $f1))
        (if (i32.ne (call_indirect $t1 (result i32) (i32.const 0)) (i32.const 2)) (then unreachable))
        (memory.init $d0 (i32.const 4) (i32.const 0) (i32.const 3))
        (if (i32.ne (i32.load8_u $m0 (i32.const 4)) (i32.const 97)) (then unreachable))
        (if (i32.ne (call $f0) (i32.const 1)) (then unreachable))
        (if (i32.ne (call $f1) (i32.const 2)) (then unreachable))
        (i32.const 0)))"#;
    let (dir, kernel) = super::rig("instance-layout", wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
