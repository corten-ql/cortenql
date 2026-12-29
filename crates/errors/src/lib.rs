//! The error type of CortenQL and the types of errors that the framework tells apart.
//!
//! Every fallible call in the framework returns `Result<T, Error>`:
//!
//! - [`error`]: [`error::Error`], a cheaply clonable value that holds any Rust error, and [`error::Kind`], which says
//!   whose failure it is.
//! - [`types`]: the error types of the framework, and the functions that attribute a failure to module code
//!   or to the framework at the borders between them.
//! - [`unset_field`]: the error for reading a field that was never set.
//!
//! Logs show the name of the Rust type of an error. Clients do not see it.
pub mod error;
pub mod types;
pub mod unset_field;

/// The old names of [`error`], until all crates use the new ones.
#[doc(hidden)]
pub mod throwable {
    use std::fmt;

    pub use crate::error::*;
    pub use crate::error::{
        CancellationError as CancellationException, Error as Throwable,
        InvalidArgumentError as IllegalArgumentException, MessageError as MessageException,
        PanicError as PanicException,
    };

    /// Use [`Error::message`] instead: the name of the type says nothing that the message does not.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct IllegalStateException(pub String);
    impl IllegalStateException {
        /// Creates the error from its message.
        pub fn new(message: impl Into<String>) -> Self {
            Self(message.into())
        }
    }
    impl fmt::Display for IllegalStateException {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.0)
        }
    }
    crate::errors_for_clients!(IllegalStateException);
}
/// The old names of [`types`], until all crates use the new ones.
#[doc(hidden)]
pub mod exceptions {
    pub use crate::types::*;
    pub use crate::types::{
        ErroneousFieldError as ErroneousFieldException, FrameworkError as FrameworkException,
        ResolverError as ResolverException, UsageError as UsageException,
    };
}
/// The old name of [`unset_field`], until all crates use the new one.
#[doc(hidden)]
pub mod unset_field_exception {
    pub use crate::unset_field::{ObjectTypeInfo, UnsetFieldError as UnsetFieldException};
}
