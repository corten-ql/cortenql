//! Posts, the pages of them, and how many an author has.
use cortenql::prelude::*;
use std::collections::HashMap;

use blog_errors::{internal, key, not_found};
use sqlx::SqlitePool;

use crate::schema::{author, mutation, post, query, Author, Post, PostConnection, PostEdge};
use crate::{required, viewer_key, with_keys, Page};

#[derive(sqlx::FromRow)]
struct PostRow {
    id: i64,
    author_id: i64,
    title: String,
    body: String,
}
impl PostRow {
    /// The author is a reference. The accounts module loads it, if somebody selects more than its ID.
    fn to_post(&self, ctx: &ResolverContext) -> Result<Post> {
        Post::builder(ctx)
            .id(ctx.global_id_for(self.id.to_string()))
            .title(self.title.clone())
            .body(self.body.clone())
            .author(ctx.node_ref::<Author>(&GlobalID::new(self.author_id.to_string()))?)
            .build()
    }
}

/// Loads posts by their IDs, for `node` and `nodes`.
#[resolver]
async fn post_node(contexts: BatchNodeContext<Post>, database: &SqlitePool) -> BatchNodeResult<Post> {
    let keys: Vec<_> = contexts.iter().filter_map(|ctx| key(ctx.id()).ok()).collect();
    let rows: Vec<PostRow> = with_keys("SELECT id, author_id, title, body FROM posts WHERE id IN", &keys)
        .build_query_as()
        .fetch_all(database)
        .await
        .map_err(internal)?;
    let rows: HashMap<_, _> = rows.into_iter().map(|row| (row.id, row)).collect();
    contexts.resolve_each(|ctx| rows.get(&key(ctx.id())?).ok_or_else(|| not_found(ctx.id()))?.to_post(ctx))
}

/// Reads only the page from the database, and one post more to see whether there is a next page.
#[resolver]
async fn posts(ctx: FieldContext<query::Posts>, database: &SqlitePool) -> FieldResult<query::Posts> {
    let page = Page::new(ctx.arguments().first()?, ctx.arguments().after()?)?;
    let mut rows: Vec<PostRow> =
        sqlx::query_as("SELECT id, author_id, title, body FROM posts WHERE id < ? ORDER BY id DESC LIMIT ?")
            .bind(page.after.unwrap_or(i64::MAX))
            .bind(page.limit + 1)
            .fetch_all(database)
            .await
            .map_err(internal)?;
    let has_next_page = rows.len() > page.limit as usize;
    rows.truncate(page.limit as usize);
    let edge = |row: &PostRow| PostEdge::builder(&ctx).node(row.to_post(&ctx)?).cursor(row.id.to_string()).build();
    let edges = rows.iter().map(edge).collect::<Result<Vec<_>>>()?;
    PostConnection::builder(&ctx).from_edges(edges, has_next_page, page.after.is_some()).build()
}

/// Needs other fields, whether or not the client selects them. One of them comes from the accounts module.
#[resolver(object = "title author { name }")]
async fn byline(ctx: FieldContext<post::Byline>) -> FieldResult<post::Byline> {
    let post = ctx.object_value().await?;
    Ok(format!("{}, by {}", post.title_or_throw()?, post.author_or_throw()?.name_or_throw()?))
}

/// A field that this module adds to the authors, with one statement for all of them.
#[resolver(object = "id")]
async fn post_count(
    contexts: BatchFieldContext<author::PostCount>,
    database: &SqlitePool,
) -> BatchFieldResult<author::PostCount> {
    let authors = contexts.object_values().await?;
    // A wrong ID is an error of its own author, below.
    let keys: Vec<Result<i64>> = authors.iter().map(|author| key(&author.id_or_throw()?)).collect();
    let valid_keys: Vec<i64> = keys.iter().flatten().copied().collect();
    let mut query = with_keys("SELECT author_id, COUNT(*) FROM posts WHERE author_id IN", &valid_keys);
    let counts: Vec<(i64, i32)> =
        query.push(" GROUP BY author_id").build_query_as().fetch_all(database).await.map_err(internal)?;
    let counts: HashMap<_, _> = counts.into_iter().collect();
    contexts.resolve_with(keys, |_, key| Ok(counts.get(&key?).copied().unwrap_or(0)))
}

/// Only runs for a client that is signed in, see `src/access.rs` of the app.
#[resolver]
async fn create_post(
    ctx: FieldContext<mutation::CreatePost>,
    database: &SqlitePool,
) -> FieldResult<mutation::CreatePost> {
    let input = ctx.arguments().input()?;
    let (title, body) = (required("title", input.title()?)?, required("body", input.body()?)?);
    let row: PostRow = sqlx::query_as(
        "INSERT INTO posts (author_id, title, body) VALUES (?, ?, ?) RETURNING id, author_id, title, body",
    )
    .bind(viewer_key(&ctx).await?)
    .bind(title)
    .bind(body)
    .fetch_one(database)
    .await
    .map_err(internal)?;
    row.to_post(&ctx).map(Some)
}
