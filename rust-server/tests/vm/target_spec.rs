//! Guards the normative target specification; no kernel behavior is tested here.
use std::fs;
use std::path::PathBuf;

fn read(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../docs")
        .join(name);
    fs::read_to_string(path).unwrap()
}

#[test]
fn target_and_qualification_are_distinct() {
    assert!(read("v3/target-abi.md").contains("normative ABI"));
    assert!(
        read("v3-vm-spec.md").contains("Kernel contract")
            || read("v3-vm-spec.md").contains("kernel contract")
    );
    assert!(read("v3/target-qualification.md").contains("historical evidence only"));
}

#[test]
fn target_inventory_and_decisions_are_present() {
    let text = read("v3/target-abi.md");
    let names = "open_ram open_disk close read1 write1 seek truncate sync mkdir exists is_dir delete rename open_directory next_entry cas1 now secure_random_bits eval";
    for name in names.split_whitespace() {
        assert!(text.contains(name), "missing fixed function {name}");
    }
    for marker in
        "[K0-CHOICE] [UNRESOLVED] unpartitioned sequentially consistent".split_whitespace()
    {
        assert!(text.contains(marker), "missing decision marker {marker}");
    }
}

#[test]
fn intent_records_have_stable_ids() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/intent-records");
    let mut ids = std::collections::HashSet::new();
    for entry in fs::read_dir(dir).unwrap() {
        let text = fs::read_to_string(entry.unwrap().path()).unwrap();
        let records = text.lines().filter_map(|line| line.strip_prefix("$id-"));
        for id in records {
            assert!(!id.is_empty());
            assert!(ids.insert(id.to_owned()), "duplicate intent ID {id}");
        }
    }
    assert!(!ids.is_empty());
}
