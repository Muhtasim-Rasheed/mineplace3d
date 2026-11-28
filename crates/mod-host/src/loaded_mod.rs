use wasmtime::Store;

use crate::{Mp3dMod, mod_state::ModState};

pub struct LoadedMod {
    pub(crate) store: Store<ModState>,
    pub(crate) bindings: Mp3dMod,
}

impl LoadedMod {
    pub fn init(&mut self) -> anyhow::Result<()> {
        self.bindings.mp3d_api_guest().call_init(&mut self.store)?;
        Ok(())
    }
}
