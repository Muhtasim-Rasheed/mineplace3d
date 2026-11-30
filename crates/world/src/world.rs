use fxhash::FxHashMap;

use crate::{
    block::BlockId,
    chunk::Chunk,
    position::{ChunkPos, GlobalPos},
};

pub struct World {
    pub chunks: FxHashMap<ChunkPos, Chunk>,
}

impl World {
    pub fn new() -> Self {
        Self {
            chunks: FxHashMap::default(),
        }
    }

    pub fn get_block(&self, pos: GlobalPos) -> Option<BlockId> {
        let (cpos, lpos) = pos.into_local();
        self.chunks.get(&cpos).map(|c| c.get(lpos))
    }

    pub fn set_block(&mut self, pos: GlobalPos, block: BlockId) {
        let (cpos, lpos) = pos.into_local();
        self.chunks
            .entry(cpos)
            .or_insert_with(Chunk::new)
            .set(lpos, block);
    }
}
