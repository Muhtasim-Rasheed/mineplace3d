pub mod loaded_mod;
pub mod manifest;
pub mod mod_host;
pub mod mod_source;
pub mod mod_state;

wasmtime::component::bindgen!({
    path: "../../wit",
    world: "mp3d-mod",
});

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModId {
    pub name: String,
    pub version: String,
}

impl ModId {
    pub fn is_valid(&self) -> bool {
        let mut chars = self.name.chars();
        let valid_first = match chars.next() {
            Some(c) => c.is_alphabetic() || c == '_' || c == '-',
            None => false,
        };
        let valid = valid_first && chars.all(|c| c.is_alphanumeric() || c == '_' || c == '-');

        valid
    }
}

impl std::fmt::Display for ModId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}@{}", self.name, self.version)
    }
}

#[cfg(test)]
mod tests {
    use crate::{mod_host::Candidate, mod_source::ModSource};

    use super::*;

    macro_rules! assert_logs_equals {
        ($( $level:ident: $msg:literal ),* $(,)?) => {{
            let mut logs = test_logger::take().into_iter();
            $(
                let Some((level, _, msg)) = logs.next() else {
                    panic!("expected another log");
                };
                println!("{level}: {msg}");
                assert_eq!(level, ::log::Level::$level);
                assert_eq!(msg, $msg);
            )*
            assert!(logs.next().is_none(), "unexpected extra logs")
        }};
    }

    #[test]
    fn base_says_hello() {
        let mut mod_host = mod_host::ModHost::new().unwrap();
        test_logger::init();
        mod_host
            .load(vec![Candidate::new(ModSource::Embedded).unwrap()])
            .unwrap();
        mod_host.init().unwrap();
        assert_logs_equals!(
            Info: "Loaded mod base",
            Info: "Initializing all mods (1)",
            Info: "[base@0.1.0-gamma] Hello, world!",
        );
    }
}

#[cfg(test)]
mod test_logger {
    use log::{Level, LevelFilter, Log, Metadata, Record};
    use std::{cell::RefCell, sync::Once};

    thread_local! {
        static LOGS: RefCell<Vec<(Level, String, String)>> = RefCell::new(Vec::new());
    }

    struct TestLogger;

    impl Log for TestLogger {
        fn enabled(&self, _: &Metadata) -> bool {
            true
        }
        fn log(&self, r: &Record) {
            if !r.target().starts_with("mod_host") {
                return;
            }
            LOGS.with(|l| {
                l.borrow_mut()
                    .push((r.level(), r.target().to_string(), r.args().to_string()))
            });
        }
        fn flush(&self) {}
    }

    pub fn init() {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            log::set_logger(&TestLogger).unwrap();
            log::set_max_level(LevelFilter::Trace);
        });
    }

    pub fn take() -> Vec<(Level, String, String)> {
        LOGS.with(|l| std::mem::take(&mut *l.borrow_mut()))
    }
}
