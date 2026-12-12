use std::fs::Metadata;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::unix::fs::MetadataExt;
use std::sync::RwLock;

static MUTATION: [RwLock<()>; 64] = [const { RwLock::new(()) }; 64];

pub(super) fn mutation_lock(metadata: &Metadata) -> &'static RwLock<()> {
    let mut key = DefaultHasher::new();
    (metadata.dev(), metadata.ino()).hash(&mut key);
    &MUTATION[(key.finish() as usize) % MUTATION.len()]
}
