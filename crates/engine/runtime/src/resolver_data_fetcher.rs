// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ResolverDataFetcher.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::viaduct_tenant_name_context::ViaductTenantNameContext;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use crate::engine_object_data_factory::EngineObjectDataFactory;
use crate::engine_result_local_context::EngineResultLocalContext;
use crate::field_resolver_dispatcher::FieldResolverDispatcher;
use crate::sync_engine_object_data_factory::SyncEngineObjectDataFactory;
use vd_engine_api::viaduct_data_fetching_environment::engine_execution_context;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 25
pub struct ResolverDataFetcher {
    pub type_name: String,
    pub field_name: String,
    field_resolver_dispatcher: FieldResolverDispatcher,
    coroutine_interop: CoroutineInterop,
    tenant_name_resolver: TenantNameResolver,
}

impl ResolverDataFetcher {
    pub fn new(type_name: String, field_name: String, field_resolver_dispatcher: FieldResolverDispatcher, coroutine_interop: CoroutineInterop, tenant_name_resolver: TenantNameResolver) -> Self {
        Self { type_name, field_name, field_resolver_dispatcher, coroutine_interop, tenant_name_resolver }
    }

    pub fn get(&self, environment: DataFetchingEnvironment) -> CompletableFuture<KotlinAny> { self.coroutine_interop.todo!("translate CallExpression at Kotlin line 45") }

    async fn resolve(&self, environment: DataFetchingEnvironment) -> Option<KotlinAny> {
        let tenant_name = self.tenant_name_resolver.resolve(self.type_name, self.field_name);
        return todo!("translate CallExpression at Kotlin line 51");
    }

    async fn resolve_with_tenant_context(&self, environment: DataFetchingEnvironment, tenant_name: Option<String>) -> Option<KotlinAny> {
        let engine_results = get_engine_results(environment);
        let engine_execution_context = environment.engine_execution_context;
        let resolver_execution_context = engine_execution_context.copy(Caller::new(tenant_name, self.type_name, self.field_name));
        let factories = build_factories(resolver_execution_context, environment, engine_results);
        return resolve_field(environment, factories, resolver_execution_context);
    }

    async fn build_factories(&self, local_execution_context: EngineExecutionContext, environment: DataFetchingEnvironment, engine_results: EngineResults) -> Factories {
        let selection_set_factory = local_execution_context.engine_selection_set_factory;
        let object_rss = self.field_resolver_dispatcher.object_selection_set;
        let object_engine_selection_set = todo!("translate SafeQualifiedExpression at Kotlin line 81");
        let object_parent_path = environment.execution_step_info.path.parent;
        let object_error_message = "add it to @Resolver's objectValueFragment before accessing it via Context.objectValue".to_owned();
        let object_value_factory = todo!("translate CallExpression at Kotlin line 97");
        let query_rss = self.field_resolver_dispatcher.query_selection_set;
        let query_engine_selection_set = todo!("translate SafeQualifiedExpression at Kotlin line 108");
        let query_error_message = "add it to @Resolver's queryValueFragment before accessing it via Context.queryValue".to_owned();
        let query_value_factory = todo!("translate CallExpression at Kotlin line 123");
        return Factories::new(object_value_factory, query_value_factory);
    }

    async fn resolve_field(&self, environment: DataFetchingEnvironment, factories: Factories, engine_execution_context: EngineExecutionContext) -> Inferred { self.field_resolver_dispatcher.resolve(environment.arguments, factories.object_value_factory, factories.query_value_factory, engine_selection_set(engine_execution_context), engine_execution_context) }

    fn get_engine_results(&self, environment: DataFetchingEnvironment) -> EngineResults {
        let engine_loader_context = environment.find_local_context_for_type();
        let query_engine_result = engine_loader_context.query_engine_result;
        let current_object_engine_result = engine_loader_context.current_object_engine_result;
        assert(current_object_engine_result.type_.name == self.type_name);
        return EngineResults::new(current_object_engine_result, query_engine_result);
    }
}

pub struct ResolverDataFetcher_Companion {

}

impl ResolverDataFetcher_Companion {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolverDataFetcher_Companion_Factories {
    pub object_value_factory: EngineObjectDataFactory,
    pub query_value_factory: EngineObjectDataFactory,
}

impl ResolverDataFetcher_Companion_Factories {
    pub fn new(object_value_factory: EngineObjectDataFactory, query_value_factory: EngineObjectDataFactory) -> Self {
        Self { object_value_factory, query_value_factory }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolverDataFetcher_Companion_EngineResults {
    pub current_object_result: ObjectEngineResult,
    pub query_result: ObjectEngineResult,
}

impl ResolverDataFetcher_Companion_EngineResults {
    pub fn new(current_object_result: ObjectEngineResult, query_result: ObjectEngineResult) -> Self {
        Self { current_object_result, query_result }
    }
}
