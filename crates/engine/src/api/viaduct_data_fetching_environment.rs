use std::any::Any;
use std::sync::Arc;

use apollo_compiler::ast::{Field, FieldDefinition};
use apollo_compiler::Node;
use viaduct_graphql::parsed_selections::FragmentDefinitions;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;

/// Describes the field that is being fetched.
///
/// Upstream this extends graphql-java's `DataFetchingEnvironment`, and code has to check which of
/// the two it was given. Here every environment is a Viaduct one, and it has only what is used.
pub trait ViaductDataFetchingEnvironment: Any + Send + Sync {
    fn engine_execution_context(&self) -> &Arc<dyn EngineExecutionContext>;
    /// All occurrences of the field that end up in the same entry of the response. Never empty.
    fn merged_field(&self) -> &[Node<Field>];
    fn field_definition(&self) -> &Node<FieldDefinition>;
    fn parent_type(&self) -> &GraphQLObjectType;
    /// The coerced arguments.
    fn arguments(&self) -> &JsonMap;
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

#[derive(Debug, Clone)]
pub struct FieldSelection {
    pub selections: Vec<Node<Field>>,
    pub fragments: Arc<FragmentDefinitions>,
    pub variables: Arc<JsonMap>,
}
