//! The posts and their comments. This module refers to authors only through the schema.
mod comments;
mod posts;

use blog_errors::{bad_input, key, parse_key, unauthenticated};
use cortenql::prelude::*;
use schema::Query;
use sqlx::{QueryBuilder, Sqlite};

cortenql::module!();

const MAX_PAGE_SIZE: i32 = 100;

/// The page of a list that a client asks for.
///
/// The cursor of an item is its primary key, and not its position. So the next page goes on after the last item that the
/// client has, also if somebody added others before it. The database finds that place with an index.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Page {
    /// The key of the item before the page. `None` for the first page.
    after: Option<i64>,
    /// How many items the page has at most.
    limit: i32,
}
impl Page {
    /// Fails if the size or the cursor is not valid.
    fn new(first: Option<i32>, after: Option<String>) -> Result<Self> {
        let limit = first.unwrap_or(DEFAULT_PAGE_SIZE);
        if limit < 1 {
            return Err(bad_input("A page has at least one item"));
        }
        if limit > MAX_PAGE_SIZE {
            return Err(bad_input(format!("A page has at most {MAX_PAGE_SIZE} items")));
        }
        let key = |cursor: String| parse_key(&cursor).ok_or_else(|| bad_input("`after` is not a cursor of this list"));
        Ok(Self { after: after.map(key).transpose()?, limit })
    }
}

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
    push_keys(&mut query, keys);
    query
}
/// Adds a list of keys, for an `IN` before it.
fn push_keys(query: &mut QueryBuilder<'static, Sqlite>, keys: &[i64]) {
    query.push(" (");
    let mut list = query.separated(", ");
    for key in keys {
        list.push_bind(*key);
    }
    query.push(")");
}
