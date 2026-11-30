use crate::mod_id::ModId;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identifier {
    pub mod_id: ModId,
    pub name: String,
}
