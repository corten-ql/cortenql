//! The comments of posts.
use cortenql::prelude::*;
use std::collections::HashMap;

use blog_errors::{internal, key, not_found};
use sqlx::{QueryBuilder, SqlitePool};

use crate::schema::{mutation, post, Author, Comment, CommentConnection, CommentEdge};
use crate::{push_keys, required, viewer_key, Page};

#[derive(sqlx::FromRow)]
struct CommentRow {
    id: i64,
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
    let keys: Vec<Result<i64>> = posts.iter().map(|post| key(&post.id_or_throw()?)).collect();
    // A query can ask for other pages under another name, as in `more: comments(after: "...")`.
    let mut posts_by_page: HashMap<Page, Vec<i64>> = HashMap::new();
    for (ctx, key) in contexts.iter().zip(&keys) {
        // A wrong ID or page is an error of its own field, below.
        if let (Ok(key), Ok(page)) = (key, page_of(ctx)) {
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
        let key = key?;
        let page = page_of(ctx)?;
        let rows = comments.get(&(page, key)).map_or(&[][..], Vec::as_slice);
        let has_next_page = rows.len() > page.limit as usize;
        let edge =
            |row: &CommentRow| CommentEdge::builder(ctx).node(row.to_comment(ctx)?).cursor(row.id.to_string()).build();
        let edges = rows.iter().take(page.limit as usize).map(edge).collect::<Result<Vec<_>>>()?;
        CommentConnection::builder(ctx).from_edges(edges, has_next_page, page.after.is_some()).build()
    })
}

fn page_of(ctx: &FieldContext<post::Comments>) -> Result<Page> {
    Page::new(ctx.arguments().first()?, ctx.arguments().after()?)
}

/// The comments on this page of each post, and one more to see whether there is a next page. The inner query stops
/// there, so a post with a million comments takes no longer than one with a hundred.
async fn comments_on_page(page: Page, posts: &[i64], database: &SqlitePool) -> Result<Vec<CommentRow>> {
    let mut query = QueryBuilder::new(
        "SELECT comments.id, post_id, comments.author_id, text FROM posts JOIN comments ON comments.id IN
            (SELECT id FROM comments WHERE post_id = posts.id AND id > ",
    );
    query.push_bind(page.after.unwrap_or(0)).push(" ORDER BY id LIMIT ").push_bind(page.limit + 1);
    push_keys(query.push(") WHERE posts.id IN"), posts);
    query.push(" ORDER BY comments.id").build_query_as().fetch_all(database).await.map_err(internal)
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
         RETURNING id, post_id, author_id, text",
    )
    .bind(viewer_key(&ctx).await?)
    .bind(text)
    .bind(key(&post_id)?)
    .fetch_optional(database)
    .await
    .map_err(internal)?;
    row.ok_or_else(|| not_found(&post_id))?.to_comment(&ctx).map(Some)
}
