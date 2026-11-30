use common::{identifier::Identifier, mod_id::ModId};

pub struct BlockDef {
    pub ident: Identifier,
}

impl BlockDef {
    pub(crate) fn air() -> Self {
        Self {
            ident: Identifier {
                mod_id: ModId {
                    name: "base".to_string(),
                    version: env!("CARGO_PKG_VERSION").to_string(),
                },
                name: "air".to_string(),
            },
        }
    }
}
