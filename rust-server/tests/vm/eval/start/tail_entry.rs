#[test]
fn entry_tail_calls_imported_function() {
    let child = r#"(module
(import "app" "mark" (func $m))
(func (export "_start") (return_call $m)))"#;
    let supplied = "(func $cb (global.set $g(i64.const 1)))";
    assert_eq!(
        crate::eval::call::call("tail-entry", child, 0, 0, 0, supplied),
        (0, 1)
    );
}
