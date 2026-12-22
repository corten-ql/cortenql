//! The posts and their comments. This module refers to authors only through the schema.
mod comments;
mod posts;

use blog_common::errors::{bad_input, key, unauthenticated};
use cortenql::prelude::*;
use schema::Query;
use sqlx::{QueryBuilder, Sqlite};

cortenql::module!();

/// The text without the space around it. Fails if nothing is left.
fn required(name: &str, text: String) -> Result<String> {
    match text.trim() {
        "" => Err(bad_input(format!("The {name} must not be empty"))),
        text => Ok(text.to_owned()),
    }
}

/// The primary key of the author who sent the request. The accounts module knows who that is, so this asks it with
/// a query. Fails if the client is not signed in.
async fn viewer_key(ctx: &ResolverContext) -> Result<i64> {
    let query: Query = ctx.query("{ viewer { id } }", Variables::new()).await?;
    let viewer = query.viewer_or_throw()?.ok_or_else(unauthenticated)?;
    key(&viewer.id_or_throw()?)
}

/// `sql` followed by a list of keys, for a statement with `IN`.
fn with_keys(sql: &str, keys: &[i64]) -> QueryBuilder<'static, Sqlite> {
    let mut query = QueryBuilder::new(sql);
    query.push(" (");
    let mut list = query.separated(", ");
    for key in keys {
        list.push_bind(*key);
    }
    query.push(")");
    query
}
