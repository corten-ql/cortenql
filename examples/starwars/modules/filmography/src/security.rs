//! Who may change characters and films.
use cortenql::prelude::*;
use cortenql::CortenQLException;
use std::fmt;

/// The `security-access` header of a request. The server puts it in the request context.
pub struct SecurityAccess(pub Option<String>);

/// The client may not do this.
#[derive(Debug)]
struct SecurityException;
impl fmt::Display for SecurityException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Insufficient permissions!")
    }
}
impl std::error::Error for SecurityException {}
impl CortenQLException for SecurityException {}

/// Fails if the client is not an admin.
pub fn require_admin(ctx: &Context) -> Result<()> {
    match ctx.request_context() {
        Some(SecurityAccess(Some(access))) if access == "admin" => Ok(()),
        _ => Err(Throwable::new(SecurityException)),
    }
}
