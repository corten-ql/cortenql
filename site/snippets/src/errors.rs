//! The page about errors.
use std::fmt;
use std::sync::Arc;

use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/errors.graphqls");
}
use generated::{book, query, Book};

#[resolver]
async fn book_of_the_week(ctx: FieldContext<query::BookOfTheWeek>) -> FieldResult<query::BookOfTheWeek> {
    Book::builder(&ctx).title("Tides").build().map(Some)
}

// ANCHOR: message
#[resolver]
async fn stars(_: FieldContext<book::Stars>) -> FieldResult<book::Stars> {
    Err(Throwable::message("The review service is down"))
}
// ANCHOR_END: message

// ANCHOR: library
/// Reads the number of stars from the answer of the review service, such as `stars=4.5`.
pub fn stars_in(answer: &str) -> Result<f64> {
    let stars = answer.trim_start_matches("stars=").parse()?;
    Ok(stars)
}
// ANCHOR_END: library

// ANCHOR: field_error
use cortenql::{ErroneousFieldException, FieldError};

#[resolver]
async fn excerpt(_: FieldContext<book::Excerpt>) -> FieldResult<book::Excerpt> {
    let mut error = FieldError::new("The publisher does not allow an excerpt");
    error.extensions.insert("code".into(), "NOT_ALLOWED".into());
    Err(ErroneousFieldException::new(vec![error]).into())
}
// ANCHOR_END: field_error

// ANCHOR: exception
#[derive(Debug)]
struct NoPrice;

impl fmt::Display for NoPrice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("The book has no price yet")
    }
}
impl std::error::Error for NoPrice {}

#[resolver]
async fn price(_: FieldContext<book::Price>) -> FieldResult<book::Price> {
    Err(Throwable::for_clients(NoPrice))
}
// ANCHOR_END: exception

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    compose([Module::new(generated::SDL, resolvers!("books")?)])?.build().await
}

// ANCHOR: builder
use cortenql::engine::api::error_reporter::Metadata;
use cortenql::engine::api::resolver_error::GraphQLError;

/// Gives clients a code for `NoPrice`. `None` keeps the default for everything else.
fn to_client(error: &Throwable, _metadata: &Metadata) -> Option<Vec<GraphQLError>> {
    error.downcast_ref::<NoPrice>()?;
    let mut error = GraphQLError::new("This book is not for sale yet");
    error.extensions.insert("code".into(), "NO_PRICE".into());
    Some(vec![error])
}

/// The same service with errors made for its clients.
pub async fn service_with_codes() -> Result<CortenQL> {
    let module = Module::new(generated::SDL, resolvers!("books")?);
    compose([module])?.with_resolver_error_builder(Arc::new(to_client)).build().await
}
// ANCHOR_END: builder

// ANCHOR: details
/// The same service, which shows the whole error while you develop.
pub async fn service_for_development() -> Result<CortenQL> {
    let module = Module::new(generated::SDL, resolvers!("books")?);
    compose([module])?.with_error_details(cfg!(debug_assertions)).build().await
}
// ANCHOR_END: details
