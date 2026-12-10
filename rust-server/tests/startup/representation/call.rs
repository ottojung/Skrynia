#[test]
fn actual_call_and_branch_spans_beyond_u16() {
    // 65536 parameters and results exceed the former u16 spans for the call,
    // the branch parameters and the return. The callee forwards all values
    // through a block branch, and the caller checks the last and first value.
    const N: usize = 65536;
    let params = format!("(param {})", "i32 ".repeat(N));
    let results = format!("(result {})", "i32 ".repeat(N));
    let gets: String = (0..N).map(|i| format!("(local.get {i})")).collect();
    let args: String = (0..N).map(|i| format!("(i32.const {i})")).collect();
    let drops = "(drop)".repeat(N - 2);
    let wat = format!(
        r#"(module
          (func $wide {params} {results}
            {gets}
            (block {params} {results}
              (br 0)))
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (call $wide {args})
            (if (i32.ne (i32.const {})) (then (unreachable)))
            {drops}
            (if (i32.ne (i32.const 0)) (then (unreachable)))
            (i32.const 0)))"#,
        N - 1
    );
    let (dir, kernel) = super::rig("wide-call-branch", &wat);
    assert!(kernel.invoke(&[]).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}
