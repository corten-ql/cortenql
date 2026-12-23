//! The resolvers of the upstream starter.

use crate::schema::{mutation, query};
use cortenql::prelude::*;

#[resolver]
async fn greeting(_: FieldContext<query::Greeting>) -> FieldResult<query::Greeting> {
    Ok(Some("Hello, World!".into()))
}

#[resolver]
async fn author(_: FieldContext<query::Author>) -> FieldResult<query::Author> {
    Ok(Some("Brian Kernighan".into()))
}

#[resolver]
async fn greet(ctx: FieldContext<query::Greet>) -> FieldResult<query::Greet> {
    Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
}

#[resolver]
async fn echo(ctx: FieldContext<mutation::Echo>) -> FieldResult<mutation::Echo> {
    ctx.arguments().message().map(Some)
}
