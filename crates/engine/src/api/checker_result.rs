//! The outcome of an access check, and the error type that module APIs implement for a denial.
use std::any::Any;
use std::fmt;
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;

use crate::api::engine_selection_set::FieldDirectives;

/// The outcome of an access check.
///
/// An error always fails the field in the result of an operation. When a resolver reads the field,
/// [`CheckerError::is_error_for_resolver`] decides, so policies can let resolvers bypass a check.
#[derive(Clone)]
pub enum CheckerResult {
    /// Grants access.
    Success,
    /// Denies access, or reports that the check could not be performed.
    Error(Arc<dyn CheckerError>),
}

/// A failed access check. Implemented by module APIs.
pub trait CheckerError: Any + Send + Sync {
    /// The failure as a [`Throwable`]. This is what the field fails with.
    fn error(&self) -> Throwable;
    /// Whether this counts as an error for a resolver that reads the field.
    fn is_error_for_resolver(&self, context: &CheckerResultContext) -> bool;
    /// Called on the error of a field's type when the check of the field itself failed too.
    /// Returns the final error for the field.
    fn combine(self: Arc<Self>, field_result: Arc<dyn CheckerError>) -> Arc<dyn CheckerError>;
}

impl CheckerResult {
    /// The error, or `None` for [`CheckerResult::Success`].
    pub fn as_error(&self) -> Option<&Arc<dyn CheckerError>> {
        match self {
            Self::Success => None,
            Self::Error(error) => Some(error),
        }
    }

    /// Combines the result for a field's type with the result for the field itself.
    pub fn combine(&self, field_result: &Self) -> Self {
        match (self, field_result) {
            (Self::Success, _) => field_result.clone(),
            (_, Self::Success) => self.clone(),
            (Self::Error(error), Self::Error(field_error)) => Self::Error(error.clone().combine(field_error.clone())),
        }
    }
}
impl fmt::Debug for CheckerResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Success => f.write_str("Success"),
            Self::Error(error) => f.debug_tuple("Error").field(&error.error()).finish(),
        }
    }
}

/// What [`CheckerError::is_error_for_resolver`] can look at to decide.
#[derive(Clone, Default)]
pub struct CheckerResultContext {
    /// The directives on the field that resolver code is reading, if available.
    pub field_directives: Option<Arc<dyn FieldDirectives>>,
}
