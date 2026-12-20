//! The page about errors.
use std::fmt;
use std::sync::Arc;

use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/errors.graphqls");
}
use generated::{book, query, Book};

struct BookOfTheWeek;

#[resolver]
impl FieldResolver<query::BookOfTheWeek> for BookOfTheWeek {
    async fn resolve(&self, ctx: FieldContext<query::BookOfTheWeek>) -> Result<Option<Book>> {
        Book::builder(&ctx).title("Tides").build().map(Some)
    }
}

// ANCHOR: message
struct Stars;

#[resolver]
impl FieldResolver<book::Stars> for Stars {
    async fn resolve(&self, _: FieldContext<book::Stars>) -> Result<Option<f64>> {
        Err(Throwable::message("The review service is down"))
    }
}
// ANCHOR_END: message

// ANCHOR: field_error
use cortenql::{ErroneousFieldException, FieldError};

struct Excerpt;

#[resolver]
impl FieldResolver<book::Excerpt> for Excerpt {
    async fn resolve(&self, _: FieldContext<book::Excerpt>) -> Result<Option<String>> {
        let mut error = FieldError::new("The publisher does not allow an excerpt");
        error.extensions.insert("code".into(), "NOT_ALLOWED".into());
        Err(ErroneousFieldException::new(vec![error]).into())
    }
}
// ANCHOR_END: field_error

// ANCHOR: exception
use cortenql::errors::throwable::CortenQLException;

#[derive(Debug)]
struct NoPrice;

impl fmt::Display for NoPrice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("The book has no price yet")
    }
}
impl std::error::Error for NoPrice {}
impl CortenQLException for NoPrice {}

struct Price;

#[resolver]
impl FieldResolver<book::Price> for Price {
    async fn resolve(&self, _: FieldContext<book::Price>) -> Result<i32> {
        Err(Throwable::new(NoPrice))
    }
}
// ANCHOR_END: exception

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    compose([Tenant::new(generated::SDL, tenant_module!("books")?)])?.build().await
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
    let tenant = Tenant::new(generated::SDL, tenant_module!("books")?);
    compose([tenant])?.with_resolver_error_builder(Arc::new(to_client)).build().await
}
// ANCHOR_END: builder
