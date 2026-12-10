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

#[test]
fn multi_value_call_fits_one_frame() {
    // Each count is independently within u16 and their cells share one
    // frame: 30000 parameters plus 30000 results use 60000 cells, so the
    // call is valid even though the two counts together exceed u16.
    let params = format!("(param {})", "i32 ".repeat(30000));
    let results = format!("(result {})", "i32 ".repeat(30000));
    let gets: String = (0..30000).map(|i| format!("(local.get {i})")).collect();
    let args = "(i32.const 7)".repeat(30000);
    let drops = "(drop)".repeat(30000);
    let wat = format!(
        r#"(module
          (func $wide {params} {results} {gets})
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (call $wide {args})
            {drops}
            (i32.const 0)))"#
    );
    let (dir, kernel) = super::rig("multi-value-call", &wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
