// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/execution/FieldUnbatchedResolverExecutorImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::base_resolvers::BaseUnbatchedFieldResolver;
use vd_tenant_api::object_base::ObjectBase;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::tenant_module_metadata::TenantModuleMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::variable_definitions::VariableFromArgumentDefinitions;
use vd_engine_api::variable_definitions::VariableFromFieldDefinitions;
use vd_engine_api::variable_definitions::VariableFromFunctionDefinitions;
use vd_shared_errors::exceptions::handle_tenant_errors_suspend;
use vd_shared_errors::exceptions::result_of_suspend;
use vd_service_api::global_id_codec::GlobalIDCodec;
use crate::resolver_execution_context_factory::FieldExecutionContextFactory;

// Kotlin line 23
pub struct FieldUnbatchedResolverExecutorImpl {
    pub object_selection_set: Option<RequiredSelectionSet>,
    pub query_selection_set: Option<RequiredSelectionSet>,
    pub is_selective: bool,
    pub resolver: Provider<Inferred>,
    pub resolver_id: String,
    resolver_context_factory: FieldExecutionContextFactory,
    resolver_name: String,
    tenant_metadata: Option<TenantModuleMetadata>,
    pub argument_variables: VariableFromArgumentDefinitions,
    pub object_field_variables: VariableFromFieldDefinitions,
    pub query_field_variables: VariableFromFieldDefinitions,
    pub variables_from_function_provider: Option<VariableFromFunctionDefinitions>,
    pub metadata: Inferred,
    pub is_batching: bool,
}

impl FieldUnbatchedResolverExecutorImpl {
    pub fn new(object_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>, is_selective: bool, resolver: Provider<Inferred>, resolver_id: String, resolver_context_factory: FieldExecutionContextFactory, resolver_name: String, tenant_metadata: Option<TenantModuleMetadata>, argument_variables: VariableFromArgumentDefinitions, object_field_variables: VariableFromFieldDefinitions, query_field_variables: VariableFromFieldDefinitions, variables_from_function_provider: Option<VariableFromFunctionDefinitions>) -> Self {
        Self { object_selection_set, query_selection_set, is_selective, resolver, resolver_id, resolver_context_factory, resolver_name, tenant_metadata, argument_variables, object_field_variables, query_field_variables, variables_from_function_provider, metadata: ResolverMetadata::for_modern(resolver_name, ResolverType::field, tenant_metadata), is_batching: false }
    }

    pub async fn batch_resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<Option<KotlinAny>>> {
        todo!("translate CallExpression at Kotlin line 53");
        let selector = selectors.first();
        let result = todo!("translate CallExpression at Kotlin line 55");
        return map_of(todo!("translate BinaryExpression at Kotlin line 58"));
    }

    async fn resolve(&self, selector: Selector, context: EngineExecutionContext) -> Option<KotlinAny> {
        let ctx = resolver_context_factory(context, context.request_context, selector.selections, selector.arguments, selector.sync_object_value_getter, selector.sync_query_value_getter);
        let resolver = mk_resolver();
        let result: Option<KotlinAny> = todo!("translate CallExpression at Kotlin line 74");
        return unwrap_field_resolver_result(result, context.global_id_codec);
    }

    fn mk_resolver(&self) -> BaseUnbatchedFieldResolver { self.resolver.get() }
}

pub struct FieldUnbatchedResolverExecutorImpl_Companion {

}

impl FieldUnbatchedResolverExecutorImpl_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn unwrap_field_resolver_result(&self, result: Option<KotlinAny>, global_id_codec: GlobalIDCodec) -> Option<KotlinAny> {
        return todo!("translate WhenExpression at Kotlin line 87");
    }
}
