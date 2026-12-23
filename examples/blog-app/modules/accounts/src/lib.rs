//! The authors, and which of them sent the request. This module knows nothing about posts.
mod viewer;

use cortenql::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

use blog_errors::{internal, key, not_found};
use schema::Author;
use sqlx::{QueryBuilder, Sqlite, SqlitePool};
pub use viewer::Viewer;

cortenql::module!();

#[derive(sqlx::FromRow)]
struct AuthorRow {
    id: i64,
    name: String,
    email: String,
}

/// Loads the authors of all posts or comments that wait for one, with a single statement. A batch never has the
/// same ID twice.
struct AuthorNode {
    database: Arc<SqlitePool>,
}
#[resolver]
#[inject(database)]
impl BatchNodeResolver<Author> for AuthorNode {
    async fn batch_resolve(&self, contexts: Vec<NodeContext<Author>>) -> Result<NodeResults<Author>> {
        let keys: Vec<_> = contexts.iter().filter_map(|ctx| key(ctx.id()).ok()).collect();
        let rows: Vec<AuthorRow> = with_keys("SELECT id, name, email FROM authors WHERE id IN", &keys)
            .build_query_as()
            .fetch_all(&*self.database)
            .await
            .map_err(internal)?;
        let rows: HashMap<_, _> = rows.into_iter().map(|row| (row.id, row)).collect();
        let author = |ctx: &NodeContext<Author>| {
            let row = rows.get(&key(ctx.id())?).ok_or_else(|| not_found(ctx.id()))?;
            Author::builder(ctx).id(ctx.id().clone()).name(row.name.clone()).email(row.email.clone()).build()
        };
        Ok(contexts.into_iter().map(|ctx| (ctx.clone(), author(&ctx))).collect())
    }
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
