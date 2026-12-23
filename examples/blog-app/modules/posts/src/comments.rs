//! The comments of posts.
use cortenql::prelude::*;
use std::collections::HashMap;

use blog_errors::{internal, key, not_found};
use sqlx::SqlitePool;

use crate::schema::{mutation, post, Author, Comment};
use crate::{required, viewer_key, with_keys};

#[derive(sqlx::FromRow)]
struct CommentRow {
    post_id: i64,
    author_id: i64,
    text: String,
}
impl CommentRow {
    fn to_comment(&self, ctx: &ResolverContext) -> Result<Comment> {
        let author = ctx.node_ref::<Author>(&GlobalID::new(self.author_id.to_string()))?;
        Comment::builder(ctx).text(self.text.clone()).author(author).build()
    }
}

/// Gets the comments of all posts of a page with one statement. The results have the order of the contexts.
#[resolver(object = "id")]
async fn comments_of_post(
    contexts: BatchFieldContext<post::Comments>,
    database: &SqlitePool,
) -> BatchFieldResult<post::Comments> {
    let posts = contexts.object_values().await?;
    let keys = posts.iter().map(|post| key(&post.id_or_throw()?)).collect::<Result<Vec<_>>>()?;
    let mut query = with_keys("SELECT post_id, author_id, text FROM comments WHERE post_id IN", &keys);
    let rows: Vec<CommentRow> =
        query.push(" ORDER BY id").build_query_as().fetch_all(database).await.map_err(internal)?;
    let mut by_post: HashMap<i64, Vec<CommentRow>> = HashMap::new();
    for row in rows {
        by_post.entry(row.post_id).or_default().push(row);
    }
    contexts
        .resolve_with(keys, |ctx, key| by_post.get(&key).into_iter().flatten().map(|row| row.to_comment(ctx)).collect())
}

/// Only runs for a client that is signed in, see `src/access.rs` of the app.
#[resolver]
async fn add_comment(
    ctx: FieldContext<mutation::AddComment>,
    database: &SqlitePool,
) -> FieldResult<mutation::AddComment> {
    let input = ctx.arguments().input()?;
    let post_id = input.post_id()?;
    let text = required("text", input.text()?)?;
    // Inserts nothing if there is no such post.
    let row: Option<CommentRow> = sqlx::query_as(
        "INSERT INTO comments (post_id, author_id, text) SELECT id, ?, ? FROM posts WHERE id = ?
         RETURNING post_id, author_id, text",
    )
    .bind(viewer_key(&ctx).await?)
    .bind(text)
    .bind(key(&post_id)?)
    .fetch_optional(database)
    .await
    .map_err(internal)?;
    row.ok_or_else(|| not_found(&post_id))?.to_comment(&ctx).map(Some)
}
