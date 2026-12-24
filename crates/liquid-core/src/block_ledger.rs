//! Durable block metadata. Payload is never serialized into the ledger.
use serde::{Deserialize, Serialize};

pub const BLOCK_BYTES: u64 = 4 * 1024 * 1024;
pub const MAX_BLOCKS: u32 = 65_536;
pub const PAGE_BLOCKS: usize = 128;
pub const MAX_DELTA_BLOCKS: usize = 2;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockRecord {
    pub index: u32,
    pub length: u32,
    pub sha256: String,
}

impl BlockRecord {
    pub fn offset(&self) -> u64 {
        u64::from(self.index) * BLOCK_BYTES
    }

    pub fn valid_for(&self, total: u64) -> bool {
        self.index < MAX_BLOCKS
            && self.offset() < total
            && u64::from(self.length) == BLOCK_BYTES.min(total - self.offset())
            && self.sha256.len() == 64
            && self.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
    }
}
