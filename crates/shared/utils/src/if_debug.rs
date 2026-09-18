// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/slf4j/IfDebug.kt
use crate::logger_property::Logger;

impl Logger {
    /// Runs the block only if debug logging is enabled for this logger.
    pub fn if_debug(&self, block: impl FnOnce(&Self)) {
        if self.is_debug_enabled() {
            block(self);
        }
    }
}
