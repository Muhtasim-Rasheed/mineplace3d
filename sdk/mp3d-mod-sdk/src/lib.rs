pub use bindings::export;
pub use bindings::exports::mp3d::api::guest::Guest as Mod;

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        $crate::bindings::mp3d::api::host::info(&::std::format!($($arg)*))
    };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        $crate::bindings::mp3d::api::host::warn(&::std::format!($($arg)*))
    };
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        $crate::bindings::mp3d::api::host::error(&::std::format!($($arg)*))
    };
}

#[doc(hidden)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "../../wit",
        world: "mp3d-mod",
        pub_export_macro: true,
        default_bindings_module: "mp3d_mod_sdk::bindings",
    });
}
