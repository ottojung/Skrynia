use libskrynia::fs::{Fd, table::Table};
#[test]
fn closed_handles_never_alias_after_many_reuses() {
    let mut table = Table::new();
    let stale = table.insert(10u32).unwrap();
    assert_eq!(stale, Fd(0));
    let mut last = stale;
    // Far beyond the former generation bound: every identifier is new,
    // so the original stale handle never resolves to a live resource.
    for _ in 0..70_000 {
        assert_eq!(table.remove(last), Some(10));
        assert!(table.get(stale).is_none());
        let fd = table.insert(10).unwrap();
        assert!(fd.0 > last.0, "identifiers increase monotonically");
        assert!(table.get(stale).is_none());
        last = fd;
    }
    assert_ne!(last, stale);
    assert_eq!(*table.get(last).unwrap(), 10);
    assert!(table.get(stale).is_none());
    assert_eq!(table.remove(stale), None);
}
