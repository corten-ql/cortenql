// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/execution/NodeUnbatchedResolverExecutorImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::base_resolvers::BaseUnbatchedNodeResolver;
use vd_tenant_api::object_base::ObjectBase;
use vd_shared_apiannotations::attribution::Attribution;
use vd_shared_apiannotations::attribution_context::AttributionContext;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::node_reference::NodeReference;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::tenant_module_metadata::TenantModuleMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantException;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::exceptions::handle_tenant_errors_suspend;
use vd_shared_errors::exceptions::result_of_suspend;
use crate::resolver_execution_context_factory::NodeExecutionContextFactory;

// Kotlin line 25
pub struct NodeUnbatchedResolverExecutorImpl {
    pub resolver: Provider<Inferred>,
    pub type_name: String,
    factory: NodeExecutionContextFactory,
    resolver_name: String,
    pub is_selective: bool,
    tenant_metadata: Option<TenantModuleMetadata>,
    pub metadata: Inferred,
    pub is_batching: bool,
}

impl NodeUnbatchedResolverExecutorImpl {
    pub fn new(resolver: Provider<Inferred>, type_name: String, factory: NodeExecutionContextFactory, resolver_name: String, is_selective: bool, tenant_metadata: Option<TenantModuleMetadata>) -> Self {
        Self { resolver, type_name, factory, resolver_name, is_selective, tenant_metadata, metadata: ResolverMetadata::for_modern(resolver_name, ResolverType::node, tenant_metadata), is_batching: false }
    }

    pub async fn resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<EngineObjectData>> {
        todo!("translate CallExpression at Kotlin line 42");
        let selector = selectors.first();
        let result = todo!("translate CallExpression at Kotlin line 44");
        return map_of(todo!("translate BinaryExpression at Kotlin line 47"));
    }

    async fn resolve(&self, id: String, selections: EngineSelectionSet, context: EngineExecutionContext) -> EngineObjectData {
        let ctx = factory(context, selections, context.request_context, id);
        let resolver = resolver.get();
        let result: Option<KotlinAny> = todo!("translate CallExpression at Kotlin line 57");
        todo!("translate TryExpression at Kotlin line 60");
    }
}

pub struct NodeUnbatchedResolverExecutorImpl_Companion {

}

impl NodeUnbatchedResolverExecutorImpl_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn unwrap_node_resolver_result(&self, result: Option<KotlinAny>) -> EngineObjectData {
        if todo!("translate IsExpression at Kotlin line 73") {
            todo!("map exception to Result at Kotlin line 74");
        };
        return todo!("translate WhenExpression at Kotlin line 77");
    }
}
