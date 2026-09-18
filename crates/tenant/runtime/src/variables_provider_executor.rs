// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/execution/VariablesProviderExecutor.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::internal_context::internal;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;
use vd_shared_apiannotations::attribution::Attribution;
use vd_shared_apiannotations::attribution_context::AttributionContext;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::variable_definitions::VariableFromFunctionDefinitions;
use vd_shared_errors::exceptions::handle_tenant_errors_suspend;
use crate::resolver_execution_context_factory::VariablesProviderContextFactory;
use crate::variables_provider_info::VariablesProviderInfo;

// Kotlin line 18
pub struct VariablesProviderExecutor {
    pub variables_provider: VariablesProviderInfo,
    pub variables_provider_context_factory: VariablesProviderContextFactory,
    pub variable_names: HashSet<String>,
}

impl VariablesProviderExecutor {
    pub fn new(variables_provider: VariablesProviderInfo, variables_provider_context_factory: VariablesProviderContextFactory) -> Self {
        Self { variables_provider, variables_provider_context_factory, variable_names: variables_provider.variables }
    }

    pub async fn provide_variables(&self, object_data: Sync, arguments: HashMap<String, Option<KotlinAny>>, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>> {
        let provider = self.variables_provider.provider.get();
        let variables_provider_ctx = self.variables_provider_context_factory.create_variables_provider_context(context, context.request_context, arguments);
        let provided_vars = todo!("translate CallExpression at Kotlin line 37");
        let normalized = normalize_variables_for_engine(provided_vars, variables_provider_ctx.internal.global_id_codec);
        todo!("translate CallExpression at Kotlin line 41");
        return normalized;
    }

    pub async fn resolve(&self, ctx: ResolveCtx, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>> { provide_variables(ctx.object_data, ctx.arguments, context) }

    async fn provide_variables(&self, provider: VariablesProvider<KotlinAny>, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> {
        todo!("translate AnnotatedExpression at Kotlin line 59");
    }
}
