use std::sync::RwLock;
use std::sync::atomic::AtomicU8;

mod grow;

pub const SIZE: u64 = 4096;
const SHARDS: u64 = 64;
pub type Page = Vec<AtomicU8>;
type Shard = RwLock<Vec<Page>>;

#[derive(Debug)]
pub struct Pages([Shard; SHARDS as usize]);

impl Default for Pages {
    fn default() -> Self {
        Self(std::array::from_fn(|_| Shard::default()))
    }
}

impl Pages {
    pub fn shard(&self, index: u64) -> &Shard {
        &self.0[(index % SHARDS) as usize]
    }
    pub fn slot(index: u64) -> usize {
        (index / SHARDS) as usize
    }
    fn count(end: u64, shard: usize) -> u64 {
        (end + SHARDS - 1 - shard as u64) / SHARDS
    }
    pub fn retain_below(&self, end: u64) {
        for (i, shard) in self.0.iter().enumerate() {
            shard
                .write()
                .unwrap()
                .truncate(Self::count(end, i) as usize);
        }
    }
}
