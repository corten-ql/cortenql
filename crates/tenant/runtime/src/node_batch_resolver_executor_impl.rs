// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/execution/NodeBatchResolverExecutorImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::node_execution_context::NodeExecutionContext;
use vd_tenant_api::base_resolvers::BaseBatchedNodeResolver;
use vd_shared_apiannotations::attribution::Attribution;
use vd_shared_apiannotations::attribution_context::AttributionContext;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::tenant_module_metadata::TenantModuleMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::batch_execution_context::invocation_context_for;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_shared_errors::exceptions::ErroneousFieldException;
use vd_shared_errors::exceptions::PassthroughException;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::exceptions::result_of_suspend;
use crate::resolver_execution_context_factory::NodeExecutionContextFactory;
use vd_tenant_shared::node_batch_context::NodeBatchContext;
use vd_tenant_shared::node_batch_context::execute_node_batch;

// Kotlin line 25
pub struct NodeBatchResolverExecutorImpl {
    pub resolver: Provider<BaseBatchedNodeResolver>,
    pub type_name: String,
    factory: NodeExecutionContextFactory,
    resolver_name: String,
    pub is_selective: bool,
    tenant_metadata: Option<TenantModuleMetadata>,
    pub metadata: Inferred,
    pub is_batching: bool,
}

impl NodeBatchResolverExecutorImpl {
    pub fn new(resolver: Provider<BaseBatchedNodeResolver>, type_name: String, factory: NodeExecutionContextFactory, resolver_name: String, is_selective: bool, tenant_metadata: Option<TenantModuleMetadata>) -> Self {
        Self { resolver, type_name, factory, resolver_name, is_selective, tenant_metadata, metadata: ResolverMetadata::for_modern(resolver_name, ResolverType::node, tenant_metadata), is_batching: true }
    }

    pub async fn resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<EngineObjectData>> {
        todo!("translate SafeQualifiedExpression at Kotlin line 41");
        return resolve(self.resolver.get(), selectors, context, instrumentation_context);
    }

    async fn resolve(&self, resolver: BaseBatchedNodeResolver, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<EngineObjectData>> { execute_node_batch(selectors, self.type_name, todo!("translate LambdaExpression at Kotlin line 59"), todo!("translate LambdaExpression at Kotlin line 71"), todo!("translate LambdaExpression at Kotlin line 75")) }

    async fn unwrap(&self, field_value: FieldValue<KotlinAny>) -> Result<EngineObjectData> {
        return todo!("translate CallExpression at Kotlin line 85");
    }

    fn unwrap_field_value(&self, field_value: FieldValue<KotlinAny>) -> EngineObjectData { NodeUnbatchedResolverExecutorImpl::unwrap_node_resolver_result(field_value.get()) }
}
