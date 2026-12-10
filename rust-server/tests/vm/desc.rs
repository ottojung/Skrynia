use libskrynia::fs::{Fd, table::Table};

#[test]
fn fd_identifiers_are_simple_monotonic_and_never_reused() {
    let mut t = Table::new();
    let mut fds = Vec::new();
    // Well past the former 65536 slot bound: identifiers are simple
    // nonnegative i32 values issued in order, with no slot policy.
    for i in 0..70_000u32 {
        let fd = t.insert(i).unwrap();
        assert_eq!(fd, Fd(i as i32));
        assert!(fd.0 >= 0);
        fds.push(fd);
    }
    for (i, fd) in fds.iter().copied().enumerate() {
        assert_eq!(*t.get(fd).unwrap(), i as u32);
    }
    let victim = fds[1234];
    assert_eq!(t.remove(victim), Some(1234));
    // A closed handle stays closed and must not alias a later resource.
    assert!(t.get(victim).is_none());
    assert_eq!(t.remove(victim), None);
    let fresh = t.insert(7777).unwrap();
    assert_ne!(fresh, victim);
    assert_eq!(fresh, Fd(70_000));
    assert_eq!(*t.get(fresh).unwrap(), 7777);
    assert!(t.get(victim).is_none());
    assert_eq!(t.remove(fresh), Some(7777));
    // Negative and never-issued identifiers are not descriptors.
    assert!(t.get(Fd(-1)).is_none());
    assert_eq!(t.remove(Fd(-3)), None);
    assert!(t.get(Fd(90_000)).is_none());
}
