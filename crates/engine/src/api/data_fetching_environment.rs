//! What the engine knows about the field it is fetching, as tenant APIs and instrumentation see it.
//!
//! The runtime implements [`CortenQLDataFetchingEnvironment`]. Selection set factories and query plan
//! conditions take it as input.
use std::any::Any;
use std::sync::Arc;

use apollo_compiler::ast::{Field, FieldDefinition};
use apollo_compiler::Node;
use cortenql_graphql::parsed_selections::FragmentDefinitions;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;

/// Describes the field that is being fetched.
///
/// Upstream this extends graphql-java's `DataFetchingEnvironment`, and code has to check which of
/// the two it was given. Here every environment is a CortenQL one, and it has only what is used.
pub trait CortenQLDataFetchingEnvironment: Any + Send + Sync {
    /// The execution context of the field. Its `field_scope` has the fragments and variables of the plan.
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
    /// The selections of this field, and what is needed to interpret them.
    fn field_selection(&self) -> FieldSelection {
        let scope = self.engine_execution_context().field_scope();
        FieldSelection {
            selections: self.merged_field().to_vec(),
            fragments: scope.fragments.clone(),
            variables: scope.variables.clone(),
        }
    }
}

/// The selections of a field as syntax, with the fragments and variables that they refer to.
#[derive(Debug, Clone)]
pub struct FieldSelection {
    /// All occurrences of the field. The selections below the field are those of all of them together.
    pub selections: Vec<Node<Field>>,
    /// The fragment definitions that the selections can spread.
    pub fragments: Arc<FragmentDefinitions>,
    /// The coerced variables that the selections can refer to.
    pub variables: Arc<JsonMap>,
}
