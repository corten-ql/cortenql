// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/slf4j/LoggerProperty.kt
use std::fmt::Display;

use log::Level;

/// A named logger over the `log` facade, which takes the place of SLF4J.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Logger {
    pub name: &'static str,
}

/// The logger named after `R`.
pub fn logger<R: ?Sized>() -> Logger {
    Logger { name: std::any::type_name::<R>() }
}

macro_rules! levels {
    ($($method:ident $level:ident),*) => {
        impl Logger {
            $(pub fn $method(&self, message: impl Display) {
                log::log!(target: self.name, Level::$level, "{message}");
            })*
        }
    };
}
levels!(error Error, warn Warn, info Info, debug Debug, trace Trace);

impl Logger {
    pub fn is_debug_enabled(&self) -> bool {
        log::log_enabled!(target: self.name, Level::Debug)
    }
}
