//! The page about `@defer`.
use cortenql::prelude::*;
use futures_util::StreamExt;

mod generated {
    cortenql::schema!("schemas/defer.graphqls");
}
use generated::{book, query, Book};

struct BookOfTheWeek;

#[resolver]
impl FieldResolver<query::BookOfTheWeek> for BookOfTheWeek {
    async fn resolve(&self, ctx: FieldContext<query::BookOfTheWeek>) -> Result<Book> {
        Book::builder(&ctx).title("Tides").build()
    }
}

struct Recommendations;

#[resolver]
impl FieldResolver<book::Recommendations> for Recommendations {
    async fn resolve(&self, _: FieldContext<book::Recommendations>) -> Result<Option<Vec<String>>> {
        Ok(Some(vec!["Salt".into(), "Harbour".into()]))
    }
}

/// The service of this page. Nothing has to be turned on for `@defer`.
pub async fn service() -> Result<CortenQL> {
    compose([Tenant::new(generated::SDL, tenant_module!("books")?)])?.build().await
}

// ANCHOR: execute
/// All payloads of a request. A server would send each one when it arrives.
pub async fn payloads(service: &CortenQL, query: &str) -> Result<Vec<serde_json::Value>> {
    let mut results = service.reactive_execute(ExecutionInput::new(query), &SchemaId::Base);
    let mut payloads = vec![];
    while let Some(result) = results.next().await {
        payloads.push(result?.to_specification().into());
    }
    Ok(payloads)
}
// ANCHOR_END: execute
