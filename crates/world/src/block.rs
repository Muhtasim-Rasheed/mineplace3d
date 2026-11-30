pub mod def;
pub mod registry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockId(u16);

impl BlockId {
    /// The air block. It defined by the game itself instead of the base mod, because without empty space we cannot really make new chunks.
    pub(crate) const AIR: Self = Self(0);
}
