//! Posts, the pages of them, and how many an author has.
use cortenql::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

use blog_contract::database::{with_keys, Database};
use blog_contract::errors::{bad_input, internal, key, not_found};
use blog_contract::schema::{author, mutation, post, query, Author, Post, PostConnection};
use blog_contract::Viewer;

use crate::required;

const MAX_PAGE_SIZE: i32 = 100;

#[derive(sqlx::FromRow)]
struct PostRow {
    id: i64,
    author_id: i64,
    title: String,
    body: String,
}
impl PostRow {
    /// The author is a reference. The accounts module loads it, if somebody selects more than its ID.
    fn to_graphql(&self, ctx: &ResolverContext) -> Result<Post> {
        Post::builder(ctx)
            .id(ctx.global_id_for(self.id.to_string()))
            .title(self.title.clone())
            .body(self.body.clone())
            .author(ctx.node_ref::<Author>(&GlobalID::new(self.author_id.to_string()))?)
            .build()
    }
}

/// Loads posts by their IDs, for `node` and `nodes`.
struct PostNode {
    database: Arc<Database>,
}
#[resolver(database)]
impl BatchNodeResolver<Post> for PostNode {
    async fn batch_resolve(&self, contexts: Vec<NodeContext<Post>>) -> Result<NodeResults<Post>> {
        let keys: Vec<_> = contexts.iter().filter_map(|ctx| key(ctx.id()).ok()).collect();
        let rows: Vec<PostRow> = with_keys("SELECT id, author_id, title, body FROM posts WHERE id IN", &keys)
            .build_query_as()
            .fetch_all(self.database.statement())
            .await
            .map_err(internal)?;
        let rows: HashMap<_, _> = rows.into_iter().map(|row| (row.id, row)).collect();
        let post =
            |ctx: &NodeContext<Post>| rows.get(&key(ctx.id())?).ok_or_else(|| not_found(ctx.id()))?.to_graphql(ctx);
        Ok(contexts.into_iter().map(|ctx| (ctx.clone(), post(&ctx))).collect())
    }
}

/// Reads only the page from the database, and one post more to see whether there is a next page.
struct Posts {
    database: Arc<Database>,
}
#[resolver(database)]
impl FieldResolver<query::Posts> for Posts {
    async fn resolve(&self, ctx: FieldContext<query::Posts>) -> Result<PostConnection> {
        let page = ctx.arguments().to_offset_limit(DEFAULT_PAGE_SIZE)?;
        if page.limit > MAX_PAGE_SIZE {
            return Err(bad_input(format!("A page has at most {MAX_PAGE_SIZE} posts")));
        }
        let rows: Vec<PostRow> =
            sqlx::query_as("SELECT id, author_id, title, body FROM posts ORDER BY id DESC LIMIT ? OFFSET ?")
                .bind(page.limit + 1)
                .bind(page.offset)
                .fetch_all(self.database.statement())
                .await
                .map_err(internal)?;
        let has_next_page = rows.len() > page.limit as usize;
        PostConnection::builder(&ctx)
            .from_slice(ctx.arguments(), rows, has_next_page, |row| row.to_graphql(&ctx).map(Some))
            .build()
    }
}

/// Needs other fields, whether or not the client selects them. One of them comes from the accounts module.
struct Byline;
#[resolver]
impl FieldResolver<post::Byline> for Byline {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("title author { name }")
    }
    async fn resolve(&self, ctx: FieldContext<post::Byline>) -> Result<String> {
        let post = ctx.object_value().await?;
        Ok(format!("{}, by {}", post.title_or_throw()?, post.author_or_throw()?.name_or_throw()?))
    }
}

/// A field that this module adds to the authors, with one statement for all of them.
struct PostCount {
    database: Arc<Database>,
}
#[resolver(database)]
impl BatchFieldResolver<author::PostCount> for PostCount {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn batch_resolve(&self, contexts: Vec<FieldContext<author::PostCount>>) -> Result<Vec<Result<i32>>> {
        let mut keys = vec![];
        for ctx in &contexts {
            keys.push(key(&ctx.object_value().await?.id_or_throw()?)?);
        }
        let mut query = with_keys("SELECT author_id, COUNT(*) FROM posts WHERE author_id IN", &keys);
        let counts: Vec<(i64, i32)> = query
            .push(" GROUP BY author_id")
            .build_query_as()
            .fetch_all(self.database.statement())
            .await
            .map_err(internal)?;
        let counts: HashMap<_, _> = counts.into_iter().collect();
        Ok(keys.iter().map(|key| Ok(counts.get(key).copied().unwrap_or(0))).collect())
    }
}

/// Only runs for a client that is signed in, see `src/access.rs` of the app.
struct CreatePost {
    database: Arc<Database>,
}
#[resolver(database)]
impl FieldResolver<mutation::CreatePost> for CreatePost {
    async fn resolve(&self, ctx: FieldContext<mutation::CreatePost>) -> Result<Option<Post>> {
        let input = ctx.arguments().input()?;
        let (title, body) = (required("title", input.title()?)?, required("body", input.body()?)?);
        let row: PostRow = sqlx::query_as(
            "INSERT INTO posts (author_id, title, body) VALUES (?, ?, ?) RETURNING id, author_id, title, body",
        )
        .bind(Viewer::of(&ctx)?.author_id)
        .bind(title)
        .bind(body)
        .fetch_one(self.database.statement())
        .await
        .map_err(internal)?;
        row.to_graphql(&ctx).map(Some)
    }
}
