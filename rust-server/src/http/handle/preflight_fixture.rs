use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

pub(super) fn kernel(calls: Arc<AtomicUsize>) -> Arc<crate::boot::Kernel> {
    let dir = std::env::temp_dir().join(format!(
        "skrynia-preflight-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let op = dir.join("operator");
    let usr = dir.join("user");
    std::fs::create_dir_all(&op).unwrap();
    std::fs::create_dir_all(&usr).unwrap();
    let wasm = dir.join("root.wasm");
    std::fs::write(
        &wasm,
        wat::parse_str(
            r#"(module
          (import "syscall" "mark" (func $mark))
          (memory (export "memory") 1)
          (func (export "skrynia_main") (param i32 i32) (result i32)
            (call $mark) (i32.const 0)))"#,
        )
        .unwrap(),
    )
    .unwrap();
    let mark = crate::EquivalentCall::new("mark", "", "", move |_| {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(vec![])
    })
    .unwrap();
    let syscalls = crate::Syscalls::optimized([mark]).unwrap();
    Arc::new(crate::boot::Kernel::start_with_syscalls(&wasm, &op, &usr, syscalls).unwrap())
}
