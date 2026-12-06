use std::sync::Arc;

use apollo_compiler::collections::{IndexMap, IndexSet};
use futures_util::future::BoxFuture;
use viaduct_errors::throwable::Throwable;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::JsonMap;

/// Variables that come from arguments, with the path of each.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VariableFromArgumentDefinitions {
    pub variables: IndexMap<String, String>,
}
impl VariableFromArgumentDefinitions {
    pub fn variable_names(&self) -> impl Iterator<Item = &str> {
        self.variables.keys().map(String::as_str)
    }
}

/// Variables that come from selected fields, with the path of each.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VariableFromFieldDefinitions {
    pub variables: IndexMap<String, String>,
}
impl VariableFromFieldDefinitions {
    pub fn variable_names(&self) -> impl Iterator<Item = &str> {
        self.variables.keys().map(String::as_str)
    }
}

/// Variables that a function of the tenant computes.
pub trait VariableFromFunctionDefinitions: Send + Sync {
    fn variable_names(&self) -> &IndexSet<String>;
    fn provide_variables<'a>(
        &'a self,
        object_data: &'a Arc<dyn SyncEngineObjectData>,
        arguments: &'a JsonMap,
        context: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>>;
}
