//! Who the client is, and what only some clients may use.
use axum::http::HeaderMap;
use blog_contract::schema::{author, mutation};
use blog_contract::Viewer;
use cortenql::prelude::*;

/// Stands for real authentication: this trusts the header `x-author-id`, as behind a gateway that sets it.
pub fn viewer(headers: &HeaderMap) -> Option<Viewer> {
    let author_id = headers.get("x-author-id")?.to_str().ok()?.parse().ok()?;
    Some(Viewer { author_id })
}

/// The engine runs these, so no resolver has to think of them.
pub fn checks() -> AccessChecks {
    let signed_in = |ctx: &Context| Viewer::of(ctx).map(|_| ());
    AccessChecks::new()
        .field(author::Email, signed_in)
        .field(mutation::CreatePost, signed_in)
        .field(mutation::AddComment, signed_in)
}
