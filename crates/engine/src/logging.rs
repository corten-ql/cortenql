//! Named loggers over the `log` crate, so that every component logs under its own target.
// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/slf4j/LoggerProperty.kt
use std::fmt::Display;

use log::Level;

/// A named logger over the `log` facade, which takes the place of SLF4J.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Logger {
    /// The target of the log records: the type name of the component.
    pub name: &'static str,
}

/// The logger named after `R`.
pub fn logger<R: ?Sized>() -> Logger {
    Logger { name: std::any::type_name::<R>() }
}

/// Defines a method on `Logger` for each of the given levels. It logs a message under the name of the logger.
macro_rules! levels {
    ($($method:ident $level:ident),*) => {
        impl Logger {
            $(pub fn $method(&self, message: impl Display) {
                log::log!(target: self.name, Level::$level, "{message}");
            })*
        }
    };
}
levels!(error Error, warn Warn);
