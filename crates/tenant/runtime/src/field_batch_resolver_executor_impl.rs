// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/execution/FieldBatchResolverExecutorImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::base_resolvers::BaseBatchedFieldResolver;
use vd_shared_apiannotations::attribution::Attribution;
use vd_shared_apiannotations::attribution_context::AttributionContext;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::tenant_module_metadata::TenantModuleMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::batch_execution_context::invocation_context_for;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::variable_definitions::VariableFromArgumentDefinitions;
use vd_engine_api::variable_definitions::VariableFromFieldDefinitions;
use vd_engine_api::variable_definitions::VariableFromFunctionDefinitions;
use vd_shared_errors::exceptions::ErroneousFieldException;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::PassthroughException;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::exceptions::handle_tenant_errors_suspend;
use vd_shared_errors::exceptions::result_of_suspend;
use vd_service_api::global_id_codec::GlobalIDCodec;
use crate::resolver_execution_context_factory::FieldExecutionContextFactory;

// Kotlin line 30
pub struct FieldBatchResolverExecutorImpl {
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

impl FieldBatchResolverExecutorImpl {
    pub fn new(object_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>, is_selective: bool, resolver: Provider<Inferred>, resolver_id: String, resolver_context_factory: FieldExecutionContextFactory, resolver_name: String, tenant_metadata: Option<TenantModuleMetadata>, argument_variables: VariableFromArgumentDefinitions, object_field_variables: VariableFromFieldDefinitions, query_field_variables: VariableFromFieldDefinitions, variables_from_function_provider: Option<VariableFromFunctionDefinitions>) -> Self {
        Self { object_selection_set, query_selection_set, is_selective, resolver, resolver_id, resolver_context_factory, resolver_name, tenant_metadata, argument_variables, object_field_variables, query_field_variables, variables_from_function_provider, metadata: ResolverMetadata::for_modern(resolver_name, ResolverType::field, tenant_metadata), is_batching: true }
    }

    pub async fn batch_resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<Option<KotlinAny>>> {
        todo!("translate SafeQualifiedExpression at Kotlin line 59");
        let contexts = selectors.todo!("translate CallExpression at Kotlin line 60");
        let resolver = resolver.get();
        let results: Option<KotlinAny> = todo!("translate CallExpression at Kotlin line 72");
        if todo!("translate IsExpression at Kotlin line 76") {
            todo!("map exception to Result at Kotlin line 77");
        };
        if selectors.len() != results.len() {
            todo!("map exception to Result at Kotlin line 80");
        };
        return selectors.zip(results.todo!("translate CallExpression at Kotlin line 88")).to_map();
    }

    async fn unwrap(&self, field_value: Option<KotlinAny>, global_id_codec: GlobalIDCodec) -> Result<Option<KotlinAny>> {
        if todo!("translate IsExpression at Kotlin line 95") {
            return Result::failure(TenantResolverException::new(TenantUsageException::new(format!("Unexpected result type that is not a FieldValue: {}", field_value)), self.resolver_id));
        };
        return todo!("translate CallExpression at Kotlin line 110");
    }

    fn unwrap_field_value(&self, field_value: FieldValue<KotlinAny>, global_id_codec: GlobalIDCodec) -> Option<KotlinAny> { FieldUnbatchedResolverExecutorImpl::unwrap_field_resolver_result(field_value.get(), global_id_codec) }
}
