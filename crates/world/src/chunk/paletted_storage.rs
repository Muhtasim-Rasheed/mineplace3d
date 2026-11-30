use bitvec::prelude::*;

use crate::{block::BlockId, chunk::CHUNK_VOL};

fn bits_for(palette_len: usize) -> usize {
    if palette_len <= 1 {
        0
    } else {
        (usize::BITS - (palette_len - 1).leading_zeros()) as usize
    }
}

/// Efficiently stores blocks by only using the fewest bits possible for the indices into the
/// palette.
pub struct PalletedStorage {
    palette: Vec<BlockId>,
    bits: usize,

    /// Empty when [`Self::bits`] is 0.
    data: BitVec<u64>,
}

impl PalletedStorage {
    pub fn new(fill: BlockId) -> Self {
        Self {
            palette: vec![fill],
            bits: 0,
            data: BitVec::new(),
        }
    }

    pub fn get(&self, i: usize) -> BlockId {
        self.palette[self.raw_get(i)]
    }

    pub fn set(&mut self, i: usize, id: BlockId) {
        // TODO: maybe don't use .iter().position()?
        let p = match self.palette.iter().position(|&b| b == id) {
            Some(p) => p,
            None => {
                self.palette.push(id);
                self.palette.len() - 1
            }
        };
        let needed = bits_for(self.palette.len());
        if needed > self.bits {
            self.resize(needed);
        }
        if self.bits != 0 {
            self.raw_set(i, p);
        } // bits == 0 means the palette has one entry and p == 0: nothing to write
    }

    fn raw_get(&self, i: usize) -> usize {
        if self.bits == 0 {
            return 0;
        }
        let bit = i * self.bits;
        let v = self.data.get(bit..bit + self.bits).unwrap();
        v.load_le()
    }

    fn raw_set(&mut self, i: usize, v: usize) {
        let bit = i * self.bits;
        self.data[bit..bit + self.bits].store_le(v);
    }

    fn resize(&mut self, new_bits: usize) {
        let old: Vec<usize> = (0..CHUNK_VOL).map(|i| self.raw_get(i)).collect();
        self.bits = new_bits;
        self.data = bitvec![u64, Lsb0; 0; CHUNK_VOL * new_bits];
        for (i, v) in old.into_iter().enumerate() {
            self.raw_set(i, v);
        }
    }
}
