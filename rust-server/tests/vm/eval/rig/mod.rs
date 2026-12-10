use libskrynia::boot::Kernel;
use std::fs;
use std::path::PathBuf;

pub struct Rig {
    pub dir: PathBuf,
    pub kernel: Kernel,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub fn rig(name: &str, root: &str) -> Rig {
    rig_bytes(name, &wat::parse_str(root).unwrap())
}

pub fn rig_bytes(name: &str, root: &[u8]) -> Rig {
    let dir = std::env::temp_dir().join(format!(
        "k2-eval-{name}-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("operator")).unwrap();
    fs::create_dir_all(dir.join("user")).unwrap();
    fs::write(dir.join("root.wasm"), root).unwrap();
    let kernel = Kernel::start(
        &dir.join("root.wasm"),
        &dir.join("operator"),
        &dir.join("user"),
    )
    .unwrap();
    Rig { dir, kernel }
}

pub fn wat_data(offset: usize, bytes: &[u8]) -> String {
    let mut s = String::from("(data (i32.const ");
    s.push_str(&offset.to_string());
    s.push_str(") \"");
    for &b in bytes {
        s.push_str(&format!("\\{b:02x}"));
    }
    s.push_str("\")");
    s
}

mod invoke;
mod large;
pub use invoke::call;
