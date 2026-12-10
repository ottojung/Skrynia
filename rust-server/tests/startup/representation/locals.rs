#[test]
fn scalar_locals_fill_the_frame_span() {
    // 32768 i32 locals occupy 32768 cells of the u16 frame; reading the last
    // one peaks at 32769 cells.
    let locals = format!("(local {})", "i32 ".repeat(32768));
    let wat = format!(
        r#"(module
          (func $many {locals} (drop (local.get 32767)))
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (call $many)
            (i32.const 0)))"#
    );
    let (dir, kernel) = super::rig("locals", &wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn simd_locals_fill_the_frame_span_in_cells() {
    // A v128 local occupies two cells: 30000 of them use 60000 cells and
    // reading the last one peaks at 60002, still within the u16 frame.
    let locals = format!("(local {})", "v128 ".repeat(30000));
    let wat = format!(
        r#"(module
          (func $many {locals} (drop (local.get 29999)))
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (call $many)
            (i32.const 0)))"#
    );
    let (dir, kernel) = super::rig("simd-locals", &wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
