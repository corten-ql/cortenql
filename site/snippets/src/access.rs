//! The page about access: what a request carries, and access checks.
use std::sync::Arc;

use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/access.graphqls");
}
use generated::{book, mutation, query, Book};

struct BookOfTheWeek;

#[resolver]
impl FieldResolver<query::BookOfTheWeek> for BookOfTheWeek {
    async fn resolve(&self, ctx: FieldContext<query::BookOfTheWeek>) -> Result<Book> {
        Book::builder(&ctx).title("Tides").purchase_price(640).build()
    }
}

// ANCHOR: in_resolver
/// Who sends the request. The HTTP server of the service finds that out.
pub struct Caller {
    /// Whether the caller works in the shop.
    pub is_staff: bool,
}

struct CloseShop;

#[resolver]
impl FieldResolver<mutation::CloseShop> for CloseShop {
    async fn resolve(&self, ctx: FieldContext<mutation::CloseShop>) -> Result<Option<bool>> {
        match ctx.request_context::<Caller>() {
            Some(Caller { is_staff: true }) => Ok(Some(true)),
            _ => Err(Throwable::message("Only staff can close the shop")),
        }
    }
}
// ANCHOR_END: in_resolver

// ANCHOR: request
/// A request of this caller.
pub fn request(query: &str, caller: Caller) -> Result<ExecutionInput> {
    ExecutionInput::builder().operation_text(query).request_context(Arc::new(caller)).build()
}
// ANCHOR_END: request

// ANCHOR: checks
/// Fails if the request is not from staff.
fn staff_only(ctx: &Context) -> Result<()> {
    match ctx.request_context::<Caller>() {
        Some(Caller { is_staff: true }) => Ok(()),
        _ => Err(Throwable::message("Only for staff")),
    }
}

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    let tenant = Tenant::new(generated::SDL, tenant_module!("books")?);
    let checks = AccessChecks::new().field(book::PurchasePrice, staff_only);
    compose([tenant])?.with_checker_executor_factory(Arc::new(checks)).build().await
}
// ANCHOR_END: checks
