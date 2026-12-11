use super::call::call;

const MAIN: &str = r#"(func(export "skrynia_main")(param i32 i32)(result i32)(i32.const 0))"#;

#[test]
fn forbidden_module_import_is_rejected_before_instantiation() {
    // The start section would trap if instantiated; validation must reject
    // the forbidden import first, yielding -3 rather than the -5 trap.
    let child = format!(
        "(module(import \"a\" \"mark\" (func))(func $init(unreachable))(start $init){MAIN})"
    );
    assert_eq!(call("forbidden-import", &child, &[],).0, -3);
}

#[test]
fn wrong_kernel_signature_is_rejected() {
    let child = format!(
        "(module(import \"skrynia_v3_2\" \"write1\" (func $w(param i64 i64)(result i32))){MAIN})"
    );
    assert_eq!(call("wrong-signature", &child, &[],).0, -3);
}

#[test]
fn non_function_kernel_import_is_rejected() {
    let child = format!("(module(import \"skrynia_v3_2\" \"write1\" (memory 1)){MAIN})");
    assert_eq!(call("memory-import", &child, &[],).0, -3);
}

#[test]
fn unknown_kernel_name_is_rejected() {
    let child = format!("(module(import \"skrynia_v3_2\" \"nope\" (func $n)){MAIN})");
    assert_eq!(call("unknown-name", &child, &[],).0, -3);
}
