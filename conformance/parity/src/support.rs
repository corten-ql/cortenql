//! What the resolvers share: the log, texts as Kotlin prints them, and a helper for batches.
use std::future::Future;

use cortenql::errors::throwable::IllegalStateException;
use cortenql::module::api::reflect::CompositeOutput;
use cortenql::module::api::resolver::ResolverField;
use cortenql::module::api::selection_set::SelectionSet;
pub(crate) use cortenql::prelude::*;
use cortenql::IllegalArgumentException;

pub(crate) use crate::schema::*;
use crate::Request;

pub(crate) fn req(ctx: &Context) -> &Request {
    ctx.request_context::<Request>().expect("every request has one")
}
pub(crate) fn log(ctx: &Context, text: String) {
    req(ctx).log.lock().expect("no resolver panics while it has the log").push(text);
}
pub(crate) fn number(id: &str) -> i32 {
    id.get(1..).and_then(|n| n.parse().ok()).unwrap_or(-1)
}
pub(crate) fn state<T>(text: impl Into<String>) -> Result<T> {
    Err(IllegalStateException(text.into()).into())
}
pub(crate) fn argument<T>(text: impl Into<String>) -> Result<T> {
    Err(IllegalArgumentException(text.into()).into())
}

/// Shows a value as Kotlin does.
pub(crate) trait Show {
    fn show(&self) -> String;
}

impl<T: Show> Show for Option<T> {
    fn show(&self) -> String {
        self.as_ref().map_or("null".into(), Show::show)
    }
}

impl<T: Show> Show for Vec<T> {
    fn show(&self) -> String {
        format!("[{}]", self.iter().map(Show::show).collect::<Vec<_>>().join(","))
    }
}

impl<T> Show for GlobalID<T> {
    fn show(&self) -> String {
        format!("{}:{}", self.type_name(), self.internal_id())
    }
}

macro_rules! show {
    ($($type:ty),*) => { $(impl Show for $type { fn show(&self) -> String { self.to_string() } })* };
}

show!(i32, i64, bool, String);

impl Show for Genre {
    fn show(&self) -> String {
        match self {
            Genre::Fiction => "FICTION",
            Genre::NonFiction => "NON_FICTION",
            Genre::Science => "SCIENCE",
        }
        .into()
    }
}

impl Show for Order {
    fn show(&self) -> String {
        match self {
            Order::Asc => "ASC",
            Order::Desc => "DESC",
            Order::Random => "RANDOM",
        }
        .into()
    }
}

/// A list as Kotlin prints it.
pub(crate) fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(", "))
}
pub(crate) fn sorted(items: impl IntoIterator<Item = String>) -> String {
    let mut items: Vec<_> = items.into_iter().collect();
    items.sort();
    list(items)
}
pub(crate) fn fields<T: CompositeOutput>(selections: &SelectionSet<T>) -> String {
    sorted(selections.selected_field_coordinates().into_iter().map(|it| it.field_name))
}

/// Resolves a batch by calling `resolve` for each context, one after the other.
pub(crate) async fn one_by_one<F: ResolverField, O: Future<Output = FieldResult<F>>>(
    contexts: BatchFieldContext<F>,
    resolve: impl Fn(FieldContext<F>) -> O,
) -> BatchFieldResult<F> {
    let mut results = vec![];
    for ctx in contexts {
        results.push(resolve(ctx).await);
    }
    Ok(results)
}
