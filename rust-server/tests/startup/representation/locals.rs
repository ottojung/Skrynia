#[test]
fn locals_above_the_former_translator_default_run() {
    let locals = format!("(local {})", "i32 ".repeat(32000));
    let wat = format!(
        r#"(module
          (func $many {locals} (drop (local.get 31999)))
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (call $many)
            (i32.const 0)))"#
    );
    let (dir, kernel) = super::rig("locals", &wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
