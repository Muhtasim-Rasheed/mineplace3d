use common::mod_id::ModId;
use fxhash::FxHashMap;

#[derive(serde::Deserialize)]
pub struct Manifest {
    pub name: String,
    pub version: String,

    /// name -> version
    pub dependencies: FxHashMap<String, String>,
}

impl Manifest {
    pub fn id(&self) -> ModId {
        ModId {
            name: self.name.clone(),
            version: self.version.clone(),
        }
    }
}
