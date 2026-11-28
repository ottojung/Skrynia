use std::{fs, path::PathBuf, sync::Arc, time::Duration};
use tokio::{sync::Semaphore, time::timeout};

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) struct KernelFixture {
    pub(super) kernel: Arc<crate::boot::Kernel>,
    _dir: TempDirGuard,
}

pub(super) fn kernel(wasm: &[u8]) -> KernelFixture {
    let dir = std::env::temp_dir().join(format!(
        "skrynia-http-response-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let operator = dir.join("operator");
    let user = dir.join("user");
    fs::create_dir_all(&operator).unwrap();
    fs::create_dir_all(&user).unwrap();
    let wasm_path = dir.join("root.wasm");
    fs::write(&wasm_path, wasm).unwrap();
    KernelFixture {
        kernel: Arc::new(crate::boot::Kernel::start(&wasm_path, &operator, &user).unwrap()),
        _dir: TempDirGuard(dir),
    }
}

pub(super) async fn wait_released(permits: &Semaphore) {
    timeout(Duration::from_secs(5), async {
        while permits.available_permits() == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("finite worker must exit and then release its permit");
}
