// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/BaseRSSAwareFieldExecutionContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_execution_context::FieldExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::handle_framework_errors_suspend;
use crate::grt_constructor_extensions::to_object_grt;

// Kotlin line 16
pub struct BaseRSSAwareFieldExecutionContextImpl<Q, A, R> {
    pub base_data: InternalContext,
    pub engine_execution_context_wrapper: EngineExecutionContextWrapper,
    pub selections: SelectionSet<R>,
    pub request_context: Option<KotlinAny>,
    pub arguments: A,
    sync_object_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>,
    sync_query_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>,
    object_cls: KClass<Object>,
    query_cls: KClass<Q>,
    pub owned_selections: Lazy<SelectionSet<R>>,
}

impl<Q, A, R> BaseRSSAwareFieldExecutionContextImpl<Q, A, R> {
    pub fn new(base_data: InternalContext, engine_execution_context_wrapper: EngineExecutionContextWrapper, selections: SelectionSet<R>, request_context: Option<KotlinAny>, arguments: A, sync_object_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>, sync_query_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>, object_cls: KClass<Object>, query_cls: KClass<Q>, owned_selections: Lazy<SelectionSet<R>>) -> Self {
        Self { base_data, engine_execution_context_wrapper, selections, request_context, arguments, sync_object_value_getter, sync_query_value_getter, object_cls, query_cls, owned_selections }
    }

    pub async fn get_object_value(&self) -> Object { todo!("translate CallExpression at Kotlin line 44") }

    pub async fn get_query_value(&self) -> Q { todo!("translate CallExpression at Kotlin line 54") }
}
