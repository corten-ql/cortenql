//! Who the client is, and what only some clients may use.
use axum::http::HeaderMap;
use cortenql::prelude::*;

use crate::errors::unauthenticated;
use crate::schema::{author, mutation};

/// The author who sent the request. The server puts it in the request context.
pub struct Viewer {
    pub author_id: i64,
}
impl Viewer {
    /// Stands for real authentication: this trusts the header `x-author-id`, as behind a gateway that sets it.
    pub fn from_headers(headers: &HeaderMap) -> Option<Self> {
        let author_id = headers.get("x-author-id")?.to_str().ok()?.parse().ok()?;
        Some(Self { author_id })
    }
    /// The author of this request. Fails if the client is not signed in.
    pub fn of(ctx: &Context) -> Result<&Self> {
        ctx.request_context().ok_or_else(unauthenticated)
    }
}

/// The engine runs these, so no resolver has to think of them.
pub fn checks() -> AccessChecks {
    let signed_in = |ctx: &Context| Viewer::of(ctx).map(|_| ());
    AccessChecks::new()
        .field(author::Email, signed_in)
        .field(mutation::CreatePost, signed_in)
        .field(mutation::AddComment, signed_in)
}
