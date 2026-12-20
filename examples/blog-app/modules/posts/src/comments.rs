//! The comments of posts.
use cortenql::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

use blog_contract::database::{with_keys, Database};
use blog_contract::errors::{internal, key, not_found};
use blog_contract::schema::{mutation, post, Author, Comment};
use blog_contract::Viewer;

use crate::required;

#[derive(sqlx::FromRow)]
struct CommentRow {
    post_id: i64,
    author_id: i64,
    text: String,
}
impl CommentRow {
    fn to_graphql(&self, ctx: &ResolverContext) -> Result<Comment> {
        let author = ctx.node_ref::<Author>(&GlobalID::new(self.author_id.to_string()))?;
        Comment::builder(ctx).text(self.text.clone()).author(author).build()
    }
}

/// Gets the comments of all posts of a page with one statement. The results have the order of the contexts.
struct CommentsOfPost {
    database: Arc<Database>,
}
#[resolver(database)]
impl BatchFieldResolver<post::Comments> for CommentsOfPost {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn batch_resolve(&self, contexts: Vec<FieldContext<post::Comments>>) -> Result<Vec<Result<Vec<Comment>>>> {
        let mut keys = vec![];
        for ctx in &contexts {
            keys.push(key(&ctx.object_value().await?.id_or_throw()?)?);
        }
        let mut query = with_keys("SELECT post_id, author_id, text FROM comments WHERE post_id IN", &keys);
        let rows: Vec<CommentRow> =
            query.push(" ORDER BY id").build_query_as().fetch_all(self.database.statement()).await.map_err(internal)?;
        let mut by_post: HashMap<i64, Vec<CommentRow>> = HashMap::new();
        for row in rows {
            by_post.entry(row.post_id).or_default().push(row);
        }
        let comments = |(ctx, key): (&FieldContext<post::Comments>, &i64)| {
            by_post.get(key).into_iter().flatten().map(|row| row.to_graphql(ctx)).collect()
        };
        Ok(contexts.iter().zip(&keys).map(comments).collect())
    }
}

/// Only runs for a client that is signed in, see `src/access.rs` of the app.
struct AddComment {
    database: Arc<Database>,
}
#[resolver(database)]
impl FieldResolver<mutation::AddComment> for AddComment {
    async fn resolve(&self, ctx: FieldContext<mutation::AddComment>) -> Result<Option<Comment>> {
        let input = ctx.arguments().input()?;
        let post_id = input.post_id()?;
        let text = required("text", input.text()?)?;
        // Inserts nothing if there is no such post.
        let row: Option<CommentRow> = sqlx::query_as(
            "INSERT INTO comments (post_id, author_id, text) SELECT id, ?, ? FROM posts WHERE id = ?
             RETURNING post_id, author_id, text",
        )
        .bind(Viewer::of(&ctx)?.author_id)
        .bind(text)
        .bind(key(&post_id)?)
        .fetch_optional(self.database.statement())
        .await
        .map_err(internal)?;
        row.ok_or_else(|| not_found(&post_id))?.to_graphql(&ctx).map(Some)
    }
}
