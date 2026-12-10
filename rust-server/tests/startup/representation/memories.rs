#[test]
fn more_than_the_former_memory_count_instantiates() {
    let memories = "(memory 1)".repeat(101);
    let wat = format!(
        r#"(module
          (memory (export "memory") 1)
          {memories}
          (func (export "skrynia_main") (param i32 i32) (result i32) (i32.const 0)))"#
    );
    let (dir, kernel) = super::rig("memories", &wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
