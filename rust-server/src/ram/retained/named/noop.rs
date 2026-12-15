use super::{Directory, Ram};
use std::{sync::mpsc, thread, time::Duration};

#[test]
fn no_op_clamp_does_not_wait_for_provider_range() {
    let dir = Directory::new();
    let owner = Ram::create_named(&dir.0).unwrap();
    owner.truncate(4096, 4096).unwrap();
    let provider = Ram::attach(&dir.0).unwrap();
    let (entered, ready) = mpsc::channel();
    let (release, proceed) = mpsc::channel();
    let task = thread::spawn(move || {
        provider
            .with_range(0, 64, |_| {
                entered.send(()).unwrap();
                proceed.recv().unwrap();
            })
            .unwrap()
    });
    ready.recv().unwrap();
    let (done, finished) = mpsc::channel();
    let clamp = thread::spawn(move || {
        owner.truncate(64, -1).unwrap();
        done.send(()).unwrap();
    });
    let result = finished.recv_timeout(Duration::from_secs(1));
    release.send(()).unwrap();
    clamp.join().unwrap();
    task.join().unwrap();
    assert!(result.is_ok(), "no-op clamp blocked an unrelated range");
}
