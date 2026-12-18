use std::fmt;
use std::sync::Arc;

use viaduct_errors::throwable::ViaductException;

use crate::api::engine_value::EngineValue;
use crate::api::graph_ql_error::GraphQLError;
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::JsonMap;
use crate::runtime::execution::composite_local_context::CompositeLocalContext;
use crate::runtime::execution::object_engine_result::{FieldCell, ObjectEngineResult};

/// What the engine makes of a fetched value.
#[derive(Clone, Default)]
pub enum EngineResult {
    #[default]
    Null,
    /// A scalar or an enum value, not coerced yet.
    Leaf(EngineValue),
    Object(ObjectEngineResult),
    /// One cell per item.
    List(Arc<[FieldCell]>),
}
impl fmt::Debug for EngineResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => f.write_str("Null"),
            Self::Leaf(value) => value.fmt(f),
            Self::Object(object) => object.fmt(f),
            Self::List(cells) => write!(f, "List({} items)", cells.len()),
        }
    }
}

/// What a data fetcher returned, with everything that came along.
#[derive(Debug, Clone, Default)]
pub struct FetchedValue {
    pub value: EngineValue,
    pub errors: Vec<GraphQLError>,
    pub local_context: CompositeLocalContext,
    /// Kotlin: `FetchedValueWithExtensions`.
    pub extensions: JsonMap,
}

/// The result of fetching a field.
#[derive(Debug, Clone, Default)]
pub struct FieldResolutionResult {
    pub engine_result: EngineResult,
    pub errors: Vec<GraphQLError>,
    pub local_context: CompositeLocalContext,
    pub extensions: JsonMap,
    /// The value from the data fetcher.
    pub original_source: EngineValue,
    pub resolution_policy: ResolutionPolicy,
}
impl FieldResolutionResult {
    pub fn from_errors(errors: Vec<GraphQLError>) -> Self {
        Self { errors, ..Self::default() }
    }
    /// The fetched value becomes the original source.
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

/// A resolver read a field that has errors.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldErrorsException {
    pub errors: Vec<GraphQLError>,
}
impl fmt::Display for FieldErrorsException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let messages: Vec<_> = self.errors.iter().map(|error| error.message.as_str()).collect();
        f.write_str(&messages.join("; "))
    }
}
impl std::error::Error for FieldErrorsException {}
impl ViaductException for FieldErrorsException {
    fn is_data_failure(&self) -> bool {
        true
    }
}
