use super::{LEVELS, descend, dirs, kernel, path_bytes};

const DIR_AT: usize = 0;
const MISS_AT: usize = 4300;

// The guest path snapshot and the walk behind `exists` both see a path past
// the removed 4096-byte snapshot bound: a present deep directory reports true
// and an absent deep child reports false, so no kernel policy rejects the
// span before the host is asked.
#[test]
fn guest_paths_past_the_removed_snapshot_bound_reach_the_host() {
    let dir = dirs("skrynia-guest-deep");
    let deepest = descend(&dir, LEVELS);
    let present = String::from_utf8(path_bytes(LEVELS)).unwrap();
    let absent = format!("{present}/nope");
    let wat = format!(
        r#"(module
 (import "skrynia_v3_3" "exists" (func $e (param i64 i64) (result i32)))
 (import "skrynia_v3_3" "write1" (func $w (param i32 i32) (result i32)))
 (memory (export "memory") 1)
 (data (i32.const {DIR_AT}) "{present}")
 (data (i32.const {MISS_AT}) "{absent}")
 (func (export "skrynia_main") (param $i i32) (param $o i32) (result i32)
  (drop (call $w (local.get $o)
    (i32.and (call $e (i64.const {DIR_AT}) (i64.const {})) (i32.const 255))))
  (drop (call $w (local.get $o)
    (i32.and (call $e (i64.const {MISS_AT}) (i64.const {})) (i32.const 255))))
  (i32.const 0)))"#,
        present.len(),
        absent.len()
    );
    assert!(present.len() > 4096);
    let k = kernel(&dir, &wat);
    drop(deepest);
    assert_eq!(k.invoke(&[]).unwrap(), vec![1, 0]);
    let _ = std::fs::remove_dir_all(&dir);
}
