// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/BaseFieldExecutionContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::base_field_execution_context::BaseFieldExecutionContext;
use vd_tenant_api::base_field_execution_context::Caller;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 12
pub struct BaseFieldExecutionContextImpl<Q, A, R> {
    pub base_data: InternalContext,
    pub engine_execution_context_wrapper: EngineExecutionContextWrapper,
    selection_set: SelectionSet<R>,
    pub request_context: Option<KotlinAny>,
    pub arguments: A,
    owned_selection_set: Lazy<SelectionSet<R>>,
    pub caller: Option<Caller>,
}

impl<Q, A, R> BaseFieldExecutionContextImpl<Q, A, R> {
    pub fn new(base_data: InternalContext, engine_execution_context_wrapper: EngineExecutionContextWrapper, selection_set: SelectionSet<R>, request_context: Option<KotlinAny>, arguments: A, owned_selection_set: Lazy<SelectionSet<R>>) -> Self {
        Self { base_data, engine_execution_context_wrapper, selection_set, request_context, arguments, owned_selection_set, caller: todo!("derive property at Kotlin line 25") }
    }

    pub fn selection_set(&self) -> SelectionSet<R> { self.selection_set }

    pub fn owned_selection_set(&self) -> SelectionSet<R> { self.owned_selection_set.value }
}
