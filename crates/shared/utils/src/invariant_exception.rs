// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/invariants/InvariantException.kt
use std::fmt;

use vd_shared_errors::throwable::{Throwable, ViaductException};

#[derive(Debug, Clone)]
pub struct InvariantException {
    class_name: String,
    field_name: String,
    cause: Throwable,
}
impl InvariantException {
    pub fn new(
        class_name: impl Into<String>,
        field_name: impl Into<String>,
        cause: Throwable,
    ) -> Self {
        Self { class_name: class_name.into(), field_name: field_name.into(), cause }
    }
}
impl fmt::Display for InvariantException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { class_name, field_name, cause } = self;
        // The cause's message, without its class name.
        let message = &**cause;
        write!(f, "Exception in invariant test of class {class_name} in field {field_name}: {message}")
    }
}
impl std::error::Error for InvariantException {}
impl ViaductException for InvariantException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        Some(&self.cause)
    }
}
