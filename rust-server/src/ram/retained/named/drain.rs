use super::{Directory, Ram};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn restart_drains_old_provider_range() {
    let dir = Directory::new();
    let owner = Ram::create_named(&dir.0).unwrap();
    owner.truncate(64, 64).unwrap();
    let attached = Ram::attach(&dir.0).unwrap();
    let (entered, ready) = mpsc::channel();
    let (release, proceed) = mpsc::channel();
    let provider = thread::spawn(move || {
        attached
            .with_range(0, 64, |_| {
                entered.send(()).unwrap();
                proceed.recv().unwrap();
            })
            .unwrap();
        assert!(attached.write_byte(0, 1).is_err());
    });
    ready.recv().unwrap();
    drop(owner);
    let path = dir.0.clone();
    let (done, finished) = mpsc::channel();
    let restart = thread::spawn(move || {
        let next = Ram::create_named(&path).unwrap();
        done.send(()).unwrap();
        next
    });
    assert!(finished.recv_timeout(Duration::from_millis(30)).is_err());
    release.send(()).unwrap();
    finished.recv_timeout(Duration::from_secs(2)).unwrap();
    provider.join().unwrap();
    let next = restart.join().unwrap();
    next.truncate(64, 64).unwrap();
    assert_eq!(next.read_byte(0), Ok(0));
}
