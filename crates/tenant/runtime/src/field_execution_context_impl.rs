// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/FieldExecutionContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_execution_context::FieldExecutionContext;
use vd_tenant_api::base_field_execution_context::ResolverOwnedSelectionsContext;
use vd_tenant_api::base_field_execution_context::SelectiveFieldExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 15
pub struct FieldExecutionContextImpl<Q> {
    pub base_data: InternalContext,
    pub engine_execution_context_wrapper: EngineExecutionContextWrapper,
    pub selections: SelectionSet<CompositeOutput>,
    pub request_context: Option<KotlinAny>,
    pub arguments: Arguments,
    pub sync_object_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>,
    pub sync_query_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>,
    pub object_cls: KClass<Object>,
    pub query_cls: KClass<Q>,
    pub owned_selections: Lazy<SelectionSet<CompositeOutput>>,
}

impl<Q> FieldExecutionContextImpl<Q> {
    pub fn new(base_data: InternalContext, engine_execution_context_wrapper: EngineExecutionContextWrapper, selections: SelectionSet<CompositeOutput>, request_context: Option<KotlinAny>, arguments: Arguments, sync_object_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>, sync_query_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>, object_cls: KClass<Object>, query_cls: KClass<Q>, owned_selections: Lazy<SelectionSet<CompositeOutput>>) -> Self {
        Self { base_data, engine_execution_context_wrapper, selections, request_context, arguments, sync_object_value_getter, sync_query_value_getter, object_cls, query_cls, owned_selections }
    }

    pub fn selections(&self) -> SelectionSet<CompositeOutput> { selection_set() }

    pub fn owned_selections(&self) -> SelectionSet<CompositeOutput> { owned_selection_set() }
}
