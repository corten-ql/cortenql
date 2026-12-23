//! Who sent the request.
use cortenql::prelude::*;

use blog_errors::unauthenticated;

use crate::schema::query;

/// The author who sent the request. The server puts it in the request context, and other modules select `viewer`.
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

/// Only refers to the author, whom `AuthorNode` loads.
#[resolver]
async fn viewer_field(ctx: FieldContext<query::Viewer>) -> FieldResult<query::Viewer> {
    let viewer = ctx.request_context::<Viewer>();
    viewer.map(|viewer| ctx.node_ref(&GlobalID::new(viewer.author_id.to_string()))).transpose()
}
