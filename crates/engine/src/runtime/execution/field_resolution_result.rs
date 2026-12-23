//! The values that fetching a field goes through.
//!
//! A data fetcher returns an `EngineValue`. `field_helpers::to_fetched_value` unpacks it into a
//! `FetchedValue`, and `field_resolver` makes a `FieldResolutionResult` of that, whose `EngineResult` has
//! the shape that the schema asks for. This result is stored in the raw value slot of the field
//! (`object_engine_result`), and `field_completer` reads it from there.
use std::fmt;
use std::sync::Arc;

use cortenql_errors::throwable::CortenQLException;

use crate::api::engine_value::EngineValue;
use crate::api::graphql_error::GraphQLError;
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::JsonMap;
use crate::runtime::execution::composite_local_context::CompositeLocalContext;
use crate::runtime::execution::field_resolver::PlainList;
use crate::runtime::execution::object_engine_result::{FieldCell, ObjectEngineResult};

/// What the engine makes of a fetched value, by the type of the field.
#[derive(Clone, Default)]
pub enum EngineResult {
    /// The value was null.
    #[default]
    Null,
    /// A scalar or an enum value, not coerced yet.
    Leaf(EngineValue),
    /// The result object that the fields below are fetched into. It can still be pending.
    Object(ObjectEngineResult),
    /// One cell per item, with the item's `FieldResolutionResult` and access check.
    List(Arc<[FieldCell]>),
    /// A list that can probably be written straight into the response. Its cells are only made if somebody needs them.
    PlainList(Arc<PlainList>),
}
/// Shows a list only by its length.
impl fmt::Debug for EngineResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => f.write_str("Null"),
            Self::Leaf(value) => value.fmt(f),
            Self::Object(object) => object.fmt(f),
            Self::List(cells) => write!(f, "List({} items)", cells.len()),
            Self::PlainList(list) => write!(f, "PlainList({} items)", list.len()),
        }
    }
}

/// What a data fetcher returned, with everything that came along.
#[derive(Debug, Clone, Default)]
pub struct FetchedValue {
    /// The data, without the `DataFetcherResult` that may have been around it.
    pub value: EngineValue,
    /// Errors that the data fetcher returned with the value.
    pub errors: Vec<GraphQLError>,
    /// The context for the fields below: from the data fetcher, or else the one of the field.
    pub local_context: CompositeLocalContext,
    /// Extensions that the data fetcher returned with the value. Upstream: `FetchedValueWithExtensions`.
    pub extensions: JsonMap,
}

/// The result of fetching a field or a list item, as it is stored in the raw value slot.
#[derive(Debug, Clone, Default)]
pub struct FieldResolutionResult {
    /// The value in the shape of the field's type.
    pub engine_result: EngineResult,
    /// Errors that came with the value. Completion adds them to the response.
    pub errors: Vec<GraphQLError>,
    /// The context for the fields below this one.
    pub local_context: CompositeLocalContext,
    /// Extensions that came with the value.
    pub extensions: JsonMap,
    /// The value from the data fetcher. It is the source of the fields below.
    pub original_source: EngineValue,
    /// How the fields below this one are resolved.
    pub resolution_policy: ResolutionPolicy,
}
impl FieldResolutionResult {
    /// A null result with these errors.
    pub fn from_errors(errors: Vec<GraphQLError>) -> Self {
        Self { errors, ..Self::default() }
    }
    /// A result with what came along with a fetched value. The fetched value becomes the original source.
    pub fn from_fetched_value(
        engine_result: EngineResult,
        fetched: FetchedValue,
        resolution_policy: ResolutionPolicy,
    ) -> Self {
        Self {
            engine_result,
            errors: fetched.errors,
            local_context: fetched.local_context,
            extensions: fetched.extensions,
            original_source: fetched.value,
            resolution_policy,
        }
    }
}

/// A resolver read a field that has errors. A data failure, not a mistake in the code.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldErrorsException {
    /// The errors of the field. The message joins their messages with `; `.
    pub errors: Vec<GraphQLError>,
}
impl fmt::Display for FieldErrorsException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let messages: Vec<_> = self.errors.iter().map(|error| error.message.as_str()).collect();
        f.write_str(&messages.join("; "))
    }
}
impl std::error::Error for FieldErrorsException {}
impl CortenQLException for FieldErrorsException {
    fn is_data_failure(&self) -> bool {
        true
    }
}
