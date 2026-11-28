use std::{fs, sync::Arc, time::Duration};
use tokio::{sync::Semaphore, time::timeout};

pub(super) fn kernel(wasm: &[u8]) -> Arc<crate::boot::Kernel> {
    let dir = std::env::temp_dir().join(format!(
        "d1-held-permit-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let _ = fs::remove_dir_all(&dir);
    let operator = dir.join("operator");
    let user = dir.join("user");
    fs::create_dir_all(&operator).unwrap();
    fs::create_dir_all(&user).unwrap();
    let wasm_path = dir.join("root.wasm");
    fs::write(&wasm_path, wasm).unwrap();
    Arc::new(crate::boot::Kernel::start(&wasm_path, &operator, &user).unwrap())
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
