use glam::{IVec3, U8Vec3};

use crate::chunk::{CHUNK_DIM, CHUNK_SIDE};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlobalPos(pub IVec3);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkPos(pub IVec3);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalPos(pub U8Vec3);

impl GlobalPos {
    pub fn into_local(self) -> (ChunkPos, LocalPos) {
        let lpos = self.0.rem_euclid(CHUNK_DIM).as_u8vec3();
        let cpos = self.0.div_euclid(CHUNK_DIM);
        (ChunkPos(cpos), LocalPos(lpos))
    }
}

impl LocalPos {
    pub fn into_global(self, cpos: ChunkPos) -> GlobalPos {
        let gpos = self.0.as_ivec3() + cpos.0 * CHUNK_DIM;
        GlobalPos(gpos)
    }

    pub fn chunk_index(self) -> usize {
        let pos = self.0.as_usizevec3();
        (pos.z * CHUNK_SIDE + pos.y) * CHUNK_SIDE + pos.x
    }
}

#[cfg(test)]
mod tests {
    use glam::{ivec3, u8vec3};

    use super::*;

    #[test]
    fn local_global_round_trip() {
        for z in -32..32 {
            for y in -32..32 {
                for x in -32..32 {
                    let gpos = GlobalPos(ivec3(x, y, z));
                    let (cpos, lpos) = gpos.into_local();
                    let gpos_new = lpos.into_global(cpos);
                    assert_eq!(gpos, gpos_new);
                }
            }
        }
    }

    #[test]
    fn chunk_index_is_correct() {
        let mut i = 0;
        for z in 0..16 {
            for y in 0..16 {
                for x in 0..16 {
                    let pos = LocalPos(u8vec3(x, y, z));
                    assert_eq!(pos.chunk_index(), i);
                    i += 1;
                }
            }
        }
    }
}
