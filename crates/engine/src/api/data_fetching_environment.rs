//! What the engine knows about the field it is fetching, as module APIs and instrumentation see it.
//!
//! The runtime implements [`CortenQLDataFetchingEnvironment`].
use std::any::Any;
use std::sync::Arc;

use apollo_compiler::ast::{Field, FieldDefinition};
use apollo_compiler::Node;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;

/// Describes the field that is being fetched.
///
/// Upstream this extends graphql-java's `DataFetchingEnvironment`, and code has to check which of
/// the two it was given. Here every environment is a CortenQL one, and it has only what is used.
pub trait CortenQLDataFetchingEnvironment: Any + Send + Sync {
    /// The execution context of the field.
    fn engine_execution_context(&self) -> &Arc<dyn EngineExecutionContext>;
    /// All occurrences of the field that end up in the same entry of the response. Never empty.
    fn merged_field(&self) -> &[Node<Field>];
    /// The definition of the field in the schema.
    fn field_definition(&self) -> &Node<FieldDefinition>;
    /// The object type that the field is resolved on.
    fn parent_type(&self) -> &GraphQLObjectType;
    /// The coerced arguments.
    fn arguments(&self) -> &JsonMap;
    /// Where the value of the field goes in the response.
    fn path(&self) -> &ResultPath;
}
