//! Who sent the request.
use cortenql::prelude::*;

use crate::errors::unauthenticated;

/// The author who sent the request. The server puts it in the request context.
pub struct Viewer {
    /// The primary key of the author.
    pub author_id: i64,
}
impl Viewer {
    /// The author of this request. Fails if the client is not signed in.
    pub fn of(ctx: &Context) -> Result<&Self> {
        ctx.request_context().ok_or_else(unauthenticated)
    }
}
