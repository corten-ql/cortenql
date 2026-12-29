//! The page about `@defer`.
use cortenql::prelude::*;
use futures_util::StreamExt;

mod generated {
    cortenql::schema!("schemas/defer.graphqls");
}
use generated::{book, query, Book};

#[resolver]
async fn book_of_the_week(ctx: FieldContext<query::BookOfTheWeek>) -> FieldResult<query::BookOfTheWeek> {
    Book::builder(&ctx).title("Tides").build()
}

#[resolver]
async fn recommendations(_: FieldContext<book::Recommendations>) -> FieldResult<book::Recommendations> {
    Ok(Some(vec!["Salt".into(), "Harbour".into()]))
}

/// The service of this page. Nothing has to be turned on for `@defer`.
pub async fn service() -> Result<CortenQL> {
    compose([Module::new(generated::SDL, resolvers!("books")?)])?.build().await
}

// ANCHOR: execute
/// All payloads of a request. A server would send each one when it arrives.
pub async fn payloads(service: &CortenQL, query: &str) -> Result<Vec<serde_json::Value>> {
    let input =
        ExecutionInput::builder().schema_id(SchemaId::Base).operation_text(query).partial_response(true).build()?;
    let mut results = service.execute(input).await?.into_payloads();
    let mut payloads = vec![];
    while let Some(result) = results.next().await {
        payloads.push(result?.to_specification().into());
    }
    Ok(payloads)
}
// ANCHOR_END: execute
