// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/EngineExecutionContext.kt
use std::collections::{HashMap, HashSet};
use vd_service_api::global_id_codec::GlobalIDCodec;

// Kotlin line 7
pub trait EngineExecutionContext {
    fn full_schema(&self) -> FullSchema;
    fn scoped_schema(&self) -> EngineSchema;
    fn active_schema(&self) -> EngineSchema;
    fn engine_selection_set_factory(&self) -> Factory;
    fn global_id_codec(&self) -> GlobalIDCodec;
    fn request_context(&self) -> Option<KotlinAny>;
    fn engine(&self) -> Engine;
    fn execution_handle(&self) -> Option<ExecutionHandle>;
    fn field_scope(&self) -> FieldExecutionScope;
    async fn resolve_selection_set(&self, selection_set: EngineSelectionSet, options: ResolveSelectionSetOptions) -> Sync;
    fn project_owned_selections(&self, selection_set: EngineSelectionSet, resolver_type: ResolverType) -> EngineSelectionSet { todo!("map exception to Result at Kotlin line 171") }
    async fn complete_selection_set(&self, selection_set: RequiredSelectionSet, arguments: HashMap<String, Option<KotlinAny>>, options: CompleteSelectionSetOptions) -> ExecutionResult;
    fn create_node_reference(&self, id: String, graph_ql_object_type: GraphQLObjectType) -> NodeReference;
    fn create_root_field_reference(&self, root_field_path: Vec<String>, type_: GraphQLObjectType, args: HashMap<String, Option<KotlinAny>>) -> RootFieldReference;
    fn has_modern_node_resolver(&self, type_name: String) -> bool;
}

pub trait EngineExecutionContext_FieldExecutionScope {
    fn fragments(&self) -> HashMap<String, FragmentDefinition>;
    fn variables(&self) -> HashMap<String, Option<KotlinAny>>;
    fn resolution_policy(&self) -> ResolutionPolicy;
    fn attribution(&self) -> ExecutionAttribution;
    fn caller(&self) -> Option<Caller> { None }
}

pub trait EngineExecutionContext_ExecutionHandle {

}
