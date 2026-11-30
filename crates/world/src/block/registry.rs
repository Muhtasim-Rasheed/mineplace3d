use common::identifier::Identifier;
use fxhash::FxHashMap;

use crate::block::{BlockId, def::BlockDef};

pub struct BlockRegistry {
    defs: Vec<BlockDef>,
    by_id: FxHashMap<Identifier, BlockId>,
    next: BlockId,
}

impl BlockRegistry {
    pub fn new() -> Self {
        let mut this = Self {
            defs: Vec::new(),
            by_id: FxHashMap::default(),
            next: BlockId(0),
        };
        assert_eq!(this.register(BlockDef::air()), BlockId::AIR);
        this
    }

    fn next(&mut self) -> BlockId {
        let next = self.next;
        self.next = BlockId(next.0 + 1);
        next
    }

    pub fn register(&mut self, def: BlockDef) -> BlockId {
        let next = self.next();
        let ident = def.ident.clone();
        self.defs.push(def);
        self.by_id.insert(ident, next);
        next
    }

    pub fn get_id(&self, ident: &Identifier) -> Option<BlockId> {
        self.by_id.get(ident).copied()
    }
}

impl std::ops::Index<BlockId> for BlockRegistry {
    type Output = BlockDef;
    fn index(&self, index: BlockId) -> &Self::Output {
        &self.defs[index.0 as usize]
    }
}
