// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/ConnectionFieldExecutionContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::connection_field_execution_context::ConnectionFieldExecutionContext;
use vd_tenant_api::base_field_execution_context::ResolverOwnedSelectionsContext;
use vd_tenant_api::base_field_execution_context::SelectiveFieldExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::connection::Connection;
use vd_tenant_api::connection_arguments::ConnectionArguments;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 15
pub struct ConnectionFieldExecutionContextImpl<Q> {
    pub base_data: InternalContext,
    pub engine_execution_context_wrapper: EngineExecutionContextWrapper,
    pub selections: SelectionSet<Connection<KotlinAny, KotlinAny>>,
    pub request_context: Option<KotlinAny>,
    pub arguments: ConnectionArguments,
    pub sync_object_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>,
    pub sync_query_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>,
    pub object_cls: KClass<Object>,
    pub query_cls: KClass<Q>,
    pub owned_selections: Lazy<SelectionSet<Connection<KotlinAny, KotlinAny>>>,
}

impl<Q> ConnectionFieldExecutionContextImpl<Q> {
    pub fn new(base_data: InternalContext, engine_execution_context_wrapper: EngineExecutionContextWrapper, selections: SelectionSet<Connection<KotlinAny, KotlinAny>>, request_context: Option<KotlinAny>, arguments: ConnectionArguments, sync_object_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>, sync_query_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>, object_cls: KClass<Object>, query_cls: KClass<Q>, owned_selections: Lazy<SelectionSet<Connection<KotlinAny, KotlinAny>>>) -> Self {
        Self { base_data, engine_execution_context_wrapper, selections, request_context, arguments, sync_object_value_getter, sync_query_value_getter, object_cls, query_cls, owned_selections }
    }

    pub fn selections(&self) -> SelectionSet<Connection<KotlinAny, KotlinAny>> { selection_set() }

    pub fn owned_selections(&self) -> SelectionSet<Connection<KotlinAny, KotlinAny>> { owned_selection_set() }
}
