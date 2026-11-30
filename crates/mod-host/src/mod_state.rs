use common::mod_id::ModId;
use wasmtime::StoreLimits;
use wasmtime_wasi::{ResourceTable, WasiCtx, WasiCtxView, WasiView};

/// Holds all state for a mod.
pub struct ModState {
    pub(crate) wasi: WasiCtx,
    pub(crate) table: ResourceTable,
    pub(crate) limits: StoreLimits,
    pub(crate) mod_id: ModId,
}

impl crate::mp3d::api::host::Host for ModState {
    fn info(&mut self, msg: String) {
        log::info!("[{}] {msg}", self.mod_id);
    }

    fn warn(&mut self, msg: String) {
        log::warn!("[{}] {msg}", self.mod_id);
    }

    fn error(&mut self, msg: String) {
        log::error!("[{}] {msg}", self.mod_id);
    }

    fn new_identifier(&mut self, name: String) -> crate::mp3d::api::host::Identifier {
        let mod_id = self.mod_id.clone().into();
        crate::mp3d::api::host::Identifier { mod_id, name }
    }
}

impl From<ModId> for crate::mp3d::api::host::ModId {
    fn from(value: ModId) -> Self {
        Self {
            name: value.name,
            version: value.version,
        }
    }
}

impl WasiView for ModState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}
