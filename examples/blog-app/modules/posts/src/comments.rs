//! The comments of posts.
use cortenql::prelude::*;
use std::collections::HashMap;

use blog_errors::{internal, key, not_found};
use sqlx::SqlitePool;

use crate::schema::{mutation, post, Author, Comment, CommentConnection};
use crate::{page_of, required, viewer_key, with_keys};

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

/// Gets a page of the comments of each post, with one statement for all posts that need the same page. The results have
/// the order of the contexts.
#[resolver(object = "id")]
async fn comments_of_post(
    contexts: BatchFieldContext<post::Comments>,
    database: &SqlitePool,
) -> BatchFieldResult<post::Comments> {
    let posts = contexts.object_values().await?;
    let keys = posts.iter().map(|post| key(&post.id_or_throw()?)).collect::<Result<Vec<_>>>()?;
    // A query can ask for other pages under another name, as in `more: comments(after: "...")`.
    let mut posts_by_page: HashMap<(i32, i32), Vec<i64>> = HashMap::new();
    for (ctx, key) in contexts.iter().zip(&keys) {
        // A wrong page is an error of its own field, below.
        if let Ok(page) = page_of(ctx.arguments()) {
            posts_by_page.entry(page).or_default().push(*key);
        }
    }
    let mut comments: HashMap<_, Vec<CommentRow>> = HashMap::new();
    for (page, keys) in posts_by_page {
        for row in comments_on_page(page, &keys, database).await? {
            comments.entry((page, row.post_id)).or_default().push(row);
        }
    }
    contexts.resolve_with(keys, |ctx, key| {
        let page = page_of(ctx.arguments())?;
        let rows = comments.get(&(page, key)).map_or(&[][..], Vec::as_slice);
        let has_next_page = rows.len() > page.1 as usize;
        CommentConnection::builder(ctx)
            .from_slice(ctx.arguments(), rows, has_next_page, |row| row.to_comment(ctx).map(Some))
            .build()
    })
}

/// The comments on this page of each post, and one more to see whether there is a next page.
async fn comments_on_page(
    (offset, limit): (i32, i32),
    posts: &[i64],
    database: &SqlitePool,
) -> Result<Vec<CommentRow>> {
    let numbered = "SELECT post_id, author_id, text, ROW_NUMBER() OVER (PARTITION BY post_id ORDER BY id) AS number
        FROM comments WHERE post_id IN";
    let mut query = with_keys(&format!("SELECT post_id, author_id, text FROM ({numbered}"), posts);
    query.push(") WHERE number > ").push_bind(offset);
    query.push(" AND number <= ").push_bind(i64::from(offset) + i64::from(limit) + 1);
    query.push(" ORDER BY post_id, number").build_query_as().fetch_all(database).await.map_err(internal)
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
