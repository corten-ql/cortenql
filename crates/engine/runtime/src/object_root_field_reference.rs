// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/ObjectRootFieldReference.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::root_field_reference::RootFieldReference;

// Kotlin line 11
pub struct ObjectRootFieldReference {
    pub root_field_path: Vec<String>,
    pub type_: GraphQLObjectType,
    pub args: HashMap<String, Option<KotlinAny>>,
    pub caller: Option<Caller>,
    resolve_once: Inferred,
}

impl ObjectRootFieldReference {
    pub fn new(root_field_path: Vec<String>, type_: GraphQLObjectType, args: HashMap<String, Option<KotlinAny>>, caller: Option<Caller>) -> Self {
        Self { root_field_path, type_, args, caller, resolve_once: ResolveOnce::new() }
    }

    pub async fn fetch(&self, selection: String) -> Option<KotlinAny> {
        let resolved = self.resolve_once.await_().unwrap_or_else(|| return None);
        return resolved.fetch(selection);
    }

    pub async fn fetch_or_null(&self, selection: String) -> Option<KotlinAny> {
        let resolved = self.resolve_once.await_().unwrap_or_else(|| return None);
        return resolved.fetch_or_null(selection);
    }

    pub async fn fetch_selections(&self) -> Vec<String> {
        let resolved = self.resolve_once.await_().unwrap_or_else(|| return vec![]);
        return resolved.fetch_selections();
    }

    pub async fn resolve_data(&self, selections: EngineSelectionSet, context: EngineExecutionContext) -> Option<EngineObjectData> { self.resolve_once.todo!("translate CallExpression at Kotlin line 49") }
}
