//! The error type of CortenQL and the classes of errors that the framework tells apart.
//!
//! Every fallible call in the framework returns `Result<T, Throwable>`:
//!
//! - [`throwable`]: [`throwable::Throwable`], a cheaply clonable error value, and
//!   [`throwable::CortenQLException`], the trait that the error types behind it implement. The trait says how an
//!   error is classified: whether module code or the framework is to blame, and whether it is a failure of data.
//! - [`exceptions`]: the error types of the framework, and the functions that attribute a failure to module code
//!   or to the framework at the borders between them.
//! - [`unset_field_exception`]: the error for reading a field that was never set.
//!
//! Error types keep a class name (the name of the Rust type), because messages and classifications depend on
//! it.
pub mod exceptions;
pub mod throwable;
pub mod unset_field_exception;
