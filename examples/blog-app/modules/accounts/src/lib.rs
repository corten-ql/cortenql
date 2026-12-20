//! The authors. This module knows nothing about posts.
use cortenql::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

use blog_contract::database::{with_keys, Database};
use blog_contract::errors::{internal, key, not_found};
use blog_contract::schema::Author;

/// The tenant module with the resolver below.
pub fn module(database: Arc<Database>) -> Result<TenantModule> {
    tenant_module!("accounts", Services::default().with(database))
}

#[derive(sqlx::FromRow)]
struct AuthorRow {
    id: i64,
    name: String,
    email: String,
}

/// Loads the authors of all posts or comments that wait for one, with a single statement. A batch never has the
/// same ID twice.
struct AuthorNode {
    database: Arc<Database>,
}
#[resolver(database)]
impl BatchNodeResolver<Author> for AuthorNode {
    async fn batch_resolve(&self, contexts: Vec<NodeContext<Author>>) -> Result<NodeResults<Author>> {
        let keys: Vec<_> = contexts.iter().filter_map(|ctx| key(ctx.id()).ok()).collect();
        let rows: Vec<AuthorRow> = with_keys("SELECT id, name, email FROM authors WHERE id IN", &keys)
            .build_query_as()
            .fetch_all(self.database.statement())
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
