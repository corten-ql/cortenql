// Ported from core/shared/errors/src/main/kotlin/viaduct/errors/HandleErrors.kt
use crate::exceptions::{
    handle_accessor_errors, handle_framework_errors, handle_tenant_errors, null_on_data_failure,
};
use crate::throwable::Throwable;

/// Entry points used by the Java compatibility profile.
pub struct HandleErrors;

impl HandleErrors {
    pub fn framework<T>(
        message: &str,
        block: impl FnOnce() -> Result<T, Throwable>,
    ) -> Result<T, Throwable> {
        handle_framework_errors(message, block)
    }

    pub fn accessor<T>(
        message: &str,
        block: impl FnOnce() -> Result<T, Throwable>,
    ) -> Result<T, Throwable> {
        handle_accessor_errors(message, block)
    }

    pub fn tenant<T>(
        op_name: &str,
        block: impl FnOnce() -> Result<T, Throwable>,
    ) -> Result<T, Throwable> {
        handle_tenant_errors(op_name, block)
    }

    pub fn data_failure_to_null<T>(
        block: impl FnOnce() -> Result<T, Throwable>,
    ) -> Result<Option<T>, Throwable> {
        null_on_data_failure(block)
    }
}
