//! What a field resolver declares about the variables of its required selections.
//!
//! `FieldResolverExecutor` returns these. `variables_resolver` has the resolvers that produce the values.
use std::sync::Arc;

use apollo_compiler::collections::{IndexMap, IndexSet};
use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::JsonMap;

/// Variables that come from arguments, with the path of each.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VariableFromArgumentDefinitions {
    /// The path into the arguments, separated by dots, by the name of the variable.
    pub variables: IndexMap<String, String>,
}
impl VariableFromArgumentDefinitions {
    /// The names of the variables, in the order of their declaration.
    pub fn variable_names(&self) -> impl Iterator<Item = &str> {
        self.variables.keys().map(String::as_str)
    }
}

/// Variables that come from selected fields, with the path of each.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VariableFromFieldDefinitions {
    /// The path through the selections, separated by dots, by the name of the variable.
    pub variables: IndexMap<String, String>,
}
impl VariableFromFieldDefinitions {
    /// The names of the variables, in the order of their declaration.
    pub fn variable_names(&self) -> impl Iterator<Item = &str> {
        self.variables.keys().map(String::as_str)
    }
}

/// Variables that a function of the module computes.
pub trait VariableFromFunctionDefinitions: Send + Sync {
    /// The variables that [`provide_variables`](Self::provide_variables) returns.
    fn variable_names(&self) -> &IndexSet<String>;
    /// Computes the values. `object_data` has the data of the required selections of the function, and
    /// `arguments` are those of the field.
    fn provide_variables<'a>(
        &'a self,
        object_data: &'a Arc<dyn SyncEngineObjectData>,
        arguments: &'a JsonMap,
        context: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>>;
}
