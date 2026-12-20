//! The resolvers of the upstream starter.

use crate::schema::{mutation, query};
use cortenql::prelude::*;

struct Greeting;
#[resolver]
impl FieldResolver<query::Greeting> for Greeting {
    async fn resolve(&self, _: FieldContext<query::Greeting>) -> Result<Option<String>> {
        Ok(Some("Hello, World!".into()))
    }
}

struct Author;
#[resolver]
impl FieldResolver<query::Author> for Author {
    async fn resolve(&self, _: FieldContext<query::Author>) -> Result<Option<String>> {
        Ok(Some("Brian Kernighan".into()))
    }
}

struct Greet;
#[resolver]
impl FieldResolver<query::Greet> for Greet {
    async fn resolve(&self, ctx: FieldContext<query::Greet>) -> Result<Option<String>> {
        Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
    }
}

struct Echo;
#[resolver]
impl FieldResolver<mutation::Echo> for Echo {
    async fn resolve(&self, ctx: FieldContext<mutation::Echo>) -> Result<Option<String>> {
        ctx.arguments().message().map(Some)
    }
}
