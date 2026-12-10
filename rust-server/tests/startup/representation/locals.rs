#[test]
fn scalar_locals_beyond_the_former_u16_frame_span() {
    // 70000 i32 locals occupy 70000 cells; reading the last one peaks at
    // 70001 cells, beyond the former u16 span.
    let locals = format!("(local {})", "i32 ".repeat(70000));
    let wat = format!(
        r#"(module
          (func $many {locals} (drop (local.get 69999)))
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (call $many)
            (i32.const 0)))"#
    );
    let (dir, kernel) = super::rig("locals", &wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn simd_locals_beyond_the_former_v128_span_in_cells() {
    // A v128 local occupies two cells: 40000 of them use 80000 cells and
    // reading the last one peaks at 80002, beyond both former u16 spans.
    let locals = format!("(local {})", "v128 ".repeat(40000));
    let wat = format!(
        r#"(module
          (func $many {locals} (drop (local.get 39999)))
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (call $many)
            (i32.const 0)))"#
    );
    let (dir, kernel) = super::rig("simd-locals", &wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
