use super::call::call;
use super::rig::wat_data;

#[test]
fn unknown_ffi_import_is_rejected() {
    let child = "(module(import \"syscall\" \"nope\" (func $n (result i64)))(func(export \"skrynia_main\")(param i32 i32)(result i32)(i32.const 0)))";
    assert_eq!(call("unknown-ffi", child, &[],).0, -3);
}

#[test]
fn configured_ffi_is_available_to_child() {
    use libskrynia::{EquivalentCall, Syscalls};
    use wasmtime::Val;
    let child = wat::parse_str(
        r#"(module
(import "syscall" "answer" (func $a(result i64)))
(import "skrynia_v3_2" "write1" (func $w(param i32 i32)(result i32)))
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
(drop(call $w(local.get $out)(i32.wrap_i64(call $a))))
(i32.const 0)))"#,
    )
    .unwrap();
    let root = format!(
        r#"(module
(import "skrynia_v3_2" "eval" (func $e(param i64 i64 i32 i32)(result i64)))
(memory(export "memory") 1)
{data}
(func(export "skrynia_main")(param $in i32)(param $out i32)(result i32)
(if(i64.ne(call $e(i64.const 0)(i64.const {len})(local.get $in)(local.get $out))(i64.const 0))(then unreachable))
(i32.const 0)))"#,
        len = child.len(),
        data = wat_data(0, &child),
    );
    let dir = std::env::temp_dir().join(format!(
        "k2-eval-ffi-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    std::fs::create_dir_all(dir.join("operator")).unwrap();
    std::fs::create_dir_all(dir.join("user")).unwrap();
    std::fs::write(dir.join("root.wasm"), wat::parse_str(&root).unwrap()).unwrap();
    let answer = EquivalentCall::new("answer", "", "l", |_| Ok(vec![Val::I64(42)])).unwrap();
    let kernel = libskrynia::boot::Kernel::start_with_syscalls(
        &dir.join("root.wasm"),
        &dir.join("operator"),
        &dir.join("user"),
        Syscalls::optimized([answer]).unwrap(),
    )
    .unwrap();
    assert_eq!(kernel.invoke(&[]).unwrap(), vec![42]);
    std::fs::remove_dir_all(dir).unwrap();
}
