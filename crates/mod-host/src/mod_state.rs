use wasmtime::StoreLimits;
use wasmtime_wasi::{ResourceTable, WasiCtx, WasiCtxView, WasiView};

use crate::ModId;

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
}

impl WasiView for ModState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}
