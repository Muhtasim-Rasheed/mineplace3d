use glam::IVec3;

use crate::{block::BlockId, chunk::paletted_storage::PalletedStorage, position::LocalPos};

mod paletted_storage;

pub const CHUNK_SIDE: usize = 16;
pub const CHUNK_DIM: IVec3 = IVec3::splat(CHUNK_SIDE as i32);
pub const CHUNK_VOL: usize = CHUNK_SIDE * CHUNK_SIDE * CHUNK_SIDE;

pub struct Chunk {
    paletted_storage: PalletedStorage,
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            paletted_storage: PalletedStorage::new(BlockId::AIR),
        }
    }

    pub fn get(&self, pos: LocalPos) -> BlockId {
        self.paletted_storage.get(pos.chunk_index())
    }

    pub fn set(&mut self, pos: LocalPos, block: BlockId) {
        self.paletted_storage.set(pos.chunk_index(), block);
    }
}
