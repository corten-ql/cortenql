//! The error type of CortenQL and the classes of errors that the framework tells apart.
//!
//! Every fallible call in the framework returns `Result<T, Error>`:
//!
//! - [`error`]: [`error::Error`], a cheaply clonable value that holds any Rust error, and [`error::Kind`], which says
//!   whose failure it is.
//! - [`exceptions`]: the error types of the framework, and the functions that attribute a failure to module code
//!   or to the framework at the borders between them.
//! - [`unset_field_exception`]: the error for reading a field that was never set.
//!
//! Logs show the name of the Rust type of an error. Clients do not see it.
pub mod error;
pub mod exceptions;
pub mod unset_field_exception;

/// The old names of [`error`], until all crates use the new ones.
#[doc(hidden)]
pub mod throwable {
    pub use crate::error::Error as Throwable;
    pub use crate::error::*;
}
