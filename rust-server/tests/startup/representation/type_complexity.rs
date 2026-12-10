#[test]
fn shared_export_types_do_not_consume_a_complexity_budget() {
    // One type, not 72,000 independently allocated types. The former
    // expanded-type counter exceeded u32::MAX despite a small valid module.
    let params = "i32 ".repeat(60_000);
    let exports: String = (0..72_000)
        .map(|i| format!(r#"(export "f{i}" (func $shared))"#))
        .collect();
    let wat = format!(
        r#"(module
          (func $shared (param {params}))
          {exports}
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (i32.const 0)))"#
    );
    let dir = std::env::temp_dir().join(format!("skrynia-type-complexity-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("operator")).unwrap();
    std::fs::create_dir_all(dir.join("user")).unwrap();
    let root = dir.join("root.wasm");
    std::fs::write(&root, wat::parse_str(wat).unwrap()).unwrap();
    let result = libskrynia::boot::Kernel::start(&root, &dir.join("operator"), &dir.join("user"))
        .and_then(|kernel| kernel.invoke(&[]).map_err(|code| code.to_string()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(result.unwrap().is_empty());
}
