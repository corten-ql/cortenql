// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/ResolverExecutionContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver_execution_context::ResolverExecutionContext;
use vd_tenant_api::root_field_call::RootFieldCall;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::type_::Type;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::node_object::NodeObject;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_shared_errors::exceptions::handle_framework_errors;

// Kotlin line 15
pub struct ResolverExecutionContextImpl<Q> {
    pub base_data: InternalContext,
    pub engine_execution_context_wrapper: EngineExecutionContextWrapper,
}

impl<Q> ResolverExecutionContextImpl<Q> {
    pub fn new(base_data: InternalContext, engine_execution_context_wrapper: EngineExecutionContextWrapper) -> Self {
        Self { base_data, engine_execution_context_wrapper }
    }

    pub async fn query(&self, operation: QueryFromAnnotation, variables: HashMap<String, Option<KotlinAny>>) -> Q { query(self.engine_execution_context_wrapper.selections_for_operation(query_type(), operation.operation_text, variables)) }

    fn query_type(&self) -> Type<Q> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 25") }

    async fn query<T>(&self, selections: SelectionSet<T>) -> Inferred { self.engine_execution_context_wrapper.query(self, selections) }

    pub fn ref_<T>(&self, id: GlobalID<T>) -> Inferred { self.engine_execution_context_wrapper.node_ref(self, id) }

    pub fn ref_<T>(&self, call: RootFieldCall<T>) -> T { self.engine_execution_context_wrapper.root_field_ref(self, call.field(), call.arguments(self)) }

    pub fn global_id_string_for<T>(&self, type_: Type<T>, internal_id: String) -> Inferred { todo!("translate CallExpression at Kotlin line 36") }
}
