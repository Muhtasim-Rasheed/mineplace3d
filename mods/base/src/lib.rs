use mp3d_mod_sdk::{Mod, export, info};

struct Base;

impl Mod for Base {
    fn init() {
        info!("Hello, world!");
    }
}

export!(Base);
