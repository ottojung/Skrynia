mod branches;
mod call;
mod features;
mod func;
mod handles;
mod instance_layout;
mod locals;
mod memories;
mod references;
mod type_complexity;

use libskrynia::boot::Kernel;
use std::fs;
use std::path::PathBuf;

fn rig(name: &str, wat: &str) -> (PathBuf, Kernel) {
    let dir = std::env::temp_dir().join(format!(
        "skrynia-representation-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("operator")).unwrap();
    fs::create_dir_all(dir.join("user")).unwrap();
    let root = dir.join("root.wasm");
    fs::write(&root, wat::parse_str(wat).unwrap()).unwrap();
    let kernel = Kernel::start(&root, &dir.join("operator"), &dir.join("user")).unwrap();
    (dir, kernel)
}
