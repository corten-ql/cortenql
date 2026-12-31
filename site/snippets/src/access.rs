//! The page about access: what a request carries, and access checks.
use std::sync::Arc;

use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/access.graphqls");
}
use generated::{book, mutation, query, Book, Receipt};

#[resolver]
async fn book_of_the_week(ctx: FieldContext<query::BookOfTheWeek>) -> FieldResult<query::BookOfTheWeek> {
    Book::builder(&ctx).title("Tides").purchase_price(640).build()
}

// ANCHOR: in_resolver
/// Who sends the request. The HTTP server of the service finds that out.
pub struct Caller {
    /// Whether the caller works in the shop.
    pub is_staff: bool,
    /// The name of the caller, if it is a customer.
    pub customer: Option<String>,
}

#[resolver]
async fn close_shop(ctx: FieldContext<mutation::CloseShop>) -> FieldResult<mutation::CloseShop> {
    match ctx.request_context::<Caller>() {
        Some(Caller { is_staff: true, .. }) => Ok(Some(true)),
        _ => Err(Error::message("Only staff can close the shop")),
    }
}
// ANCHOR_END: in_resolver

#[resolver]
async fn order_books(_: FieldContext<mutation::OrderBooks>) -> FieldResult<mutation::OrderBooks> {
    Ok(Some(true))
}

// ANCHOR: access_check
#[access_check]
async fn small_orders_of_staff(ctx: FieldCheckContext<mutation::OrderBooks>) -> Result<()> {
    staff_only(&ctx)?;
    if ctx.arguments().count()? > 100 {
        return Err(Error::message("Order at most 100 books at once"));
    }
    Ok(())
}
// ANCHOR_END: access_check

#[resolver]
async fn receipt(ctx: FieldContext<query::Receipt>) -> FieldResult<query::Receipt> {
    Receipt::builder(&ctx).customer("Ana").total(640).build().map(Some)
}

// ANCHOR: type_check
#[access_check(object = "customer")]
async fn only_the_customer(ctx: TypeCheckContext<Receipt>) -> Result<()> {
    let customer = ctx.object_value()?.try_customer()?;
    match ctx.request_context::<Caller>() {
        Some(caller) if caller.customer == Some(customer) => Ok(()),
        _ => Err(Error::message("Only for the customer")),
    }
}
// ANCHOR_END: type_check

// ANCHOR: request
/// A request of this caller.
pub fn request(query: &str, caller: Caller) -> Result<ExecutionInput> {
    ExecutionInput::builder().schema_id(SchemaId::Base).operation_text(query).request_context(Arc::new(caller)).build()
}
// ANCHOR_END: request

// ANCHOR: checks
/// Fails if the request is not from staff.
fn staff_only(ctx: &Context) -> Result<()> {
    match ctx.request_context::<Caller>() {
        Some(Caller { is_staff: true, .. }) => Ok(()),
        _ => Err(Error::message("Only for staff")),
    }
}

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    let module = Module::new(generated::SDL, resolvers!("books")?);
    let checks = AccessChecks::new().field(book::PurchasePrice, staff_only);
    compose([module])?.with_checker_executor_factory(Arc::new(checks)).build().await
}
// ANCHOR_END: checks
