// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/ResolverDataFetcherInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::engine_result_local_context::EngineResultLocalContext;
use crate::field_resolver_dispatcher::FieldResolverDispatcher;
use vd_engine_api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use crate::default_coroutine_interop::DefaultCoroutineInterop;
use crate::resolver_data_fetcher::ResolverDataFetcher;
use crate::tenant_name_resolver::TenantNameResolver;
use crate::instrumented_field_resolver_dispatcher::InstrumentedFieldResolverDispatcher;
use crate::mat_source::supplies_field;
use vd_shared_graphql::graph_ql_oss_extensions::as_named_element;

// Kotlin line 26
pub struct ResolverDataFetcherInstrumentation {
    dispatcher_registry: DispatcherRegistry,
    resolver_instrumentation: ViaductResolverInstrumentation,
    coroutine_interop: CoroutineInterop,
    tenant_name_resolver: TenantNameResolver,
}

impl ResolverDataFetcherInstrumentation {
    pub fn new(dispatcher_registry: DispatcherRegistry, resolver_instrumentation: ViaductResolverInstrumentation, coroutine_interop: CoroutineInterop, tenant_name_resolver: TenantNameResolver) -> Self {
        Self { dispatcher_registry, resolver_instrumentation, coroutine_interop, tenant_name_resolver }
    }

    pub fn create_state(&self, parameters: InstrumentationCreateStateParameters) -> Option<InstrumentationState> { None }

    pub fn instrument_data_fetcher(&self, data_fetcher: DataFetcher<KotlinAny>, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> DataFetcher<KotlinAny> {
        let df_env = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 42");
        let resolution_policy = df_env.engine_execution_context.field_scope.resolution_policy;
        if resolution_policy == ResolutionPolicy::parent_managed {
            return data_fetcher;
        };
        let type_name = df_env.parent_type.as_named_element().name;
        let field_name = df_env.field_definition.name;
        if is_supplied_by_parent(df_env, field_name) {
            return data_fetcher;
        };
        let resolver_dispatcher = resolver_dispatcher(type_name, field_name).unwrap_or_else(|| return data_fetcher);
        let instrumented_dispatcher = InstrumentedFieldResolverDispatcher::new(resolver_dispatcher, self.resolver_instrumentation, todo!("translate BinaryExpression at Kotlin line 57"));
        return ResolverDataFetcher::new(type_name, field_name, instrumented_dispatcher, self.coroutine_interop, self.tenant_name_resolver);
    }

    fn is_supplied_by_parent(&self, environment: ViaductDataFetchingEnvironment, field_name: String) -> bool {
        let parent_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 73").unwrap_or_else(|| return false);
        let parent = todo!("translate SafeQualifiedExpression at Kotlin line 74").unwrap_or_else(|| return false);
        return todo!("translate SafeQualifiedExpression at Kotlin line 75") == true;
    }

    pub fn has_resolver(&self, type_name: String, field_name: String) -> bool {
        return resolver_dispatcher(type_name, field_name) != None;
    }

    fn resolver_dispatcher(&self, type_name: String, field_name: String) -> Option<FieldResolverDispatcher> {
        return self.dispatcher_registry.get_field_resolver_dispatcher(type_name, field_name);
    }
}
