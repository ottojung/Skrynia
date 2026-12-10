use crate::eval::rig::call;

#[test]
fn imported_function_as_start_section() {
    let child = r#"(module
(import "app" "mark" (func $m))
(start $m))"#;
    let supplied = "(func $cb (global.set $g(i64.const 1)))";
    assert_eq!(call("direct-start", child, 0, 0, 0, supplied), (0, 1));
}

#[test]
fn imported_function_as_exported_start() {
    let child = r#"(module
(import "app" "mark" (func $m))
(export "_start" (func $m)))"#;
    let supplied = "(func $cb (global.set $g(i64.const 1)))";
    assert_eq!(call("direct-export", child, 0, 0, 0, supplied), (0, 1));
}

#[test]
fn entry_tail_calls_imported_function() {
    let child = r#"(module
(import "app" "mark" (func $m))
(func (export "_start") (return_call $m)))"#;
    let supplied = "(func $cb (global.set $g(i64.const 1)))";
    assert_eq!(call("tail-import", child, 0, 0, 0, supplied), (0, 1));
}
