#[test]
fn function_types_wider_than_the_former_dependency_default_run() {
    let params = "(param i32)".repeat(1500);
    let args = "(i32.const 7)".repeat(1500);
    let wat = format!(
        r#"(module
          (func $wide {params} (result i32) (local.get 1499))
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (drop (call $wide {args}))
            (i32.const 0)))"#
    );
    let (dir, kernel) = super::rig("wide-func", &wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn independent_parameter_and_result_counts_may_exceed_u16_in_sum() {
    // The type stores each length separately. Its unused definition does not
    // require a combined u16 frame or execute a call.
    let params = "i32 ".repeat(40000);
    let results = "i64 ".repeat(40000);
    let wat = format!(
        r#"(module
          (type (func (param {params}) (result {results})))
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (i32.const 0)))"#
    );
    let (dir, kernel) = super::rig("combined-func-type", &wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
