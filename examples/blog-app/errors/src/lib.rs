//! The errors that clients get, each with a `code` in its extensions.
//!
//! The message of any other error would reach the client too, after the name of its type. So failures of the
//! database are logged here, and the client only learns that there was one.
use cortenql::prelude::*;
use cortenql::{ErroneousFieldException, FieldError};

fn error(code: &str, message: impl Into<String>) -> Throwable {
    let mut error = FieldError::new(message);
    error.extensions.insert("code".into(), code.into());
    ErroneousFieldException::new(vec![error]).into()
}
/// The client has to sign in.
pub fn unauthenticated() -> Throwable {
    error("UNAUTHENTICATED", "Sign in first")
}
/// The client sent something that it can correct.
pub fn bad_input(message: impl Into<String>) -> Throwable {
    error("BAD_USER_INPUT", message)
}
/// There is no object with this ID.
pub fn not_found<T>(id: &GlobalID<T>) -> Throwable {
    error("NOT_FOUND", format!("There is no {} with the ID {}", id.type_name(), id.internal_id()))
}
/// For `map_err` after a statement.
pub fn internal(cause: sqlx::Error) -> Throwable {
    tracing::error!(%cause, "a statement failed");
    error("INTERNAL", "Something went wrong")
}

/// The primary key in a global ID. Clients can send any text.
pub fn key<T>(id: &GlobalID<T>) -> Result<i64> {
    parse_key(id.internal_id()).ok_or_else(|| not_found(id))
}
/// The primary key in this text, if the text is how we write it. `01` and `+1` are not: each object has one ID, by which
/// clients recognize it.
pub fn parse_key(text: &str) -> Option<i64> {
    text.parse().ok().filter(|key: &i64| key.to_string() == text)
}
