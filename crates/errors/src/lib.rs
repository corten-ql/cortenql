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
