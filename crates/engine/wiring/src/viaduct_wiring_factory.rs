// Draft only. Source core/engine/wiring/src/main/kotlin/viaduct/engine/ViaductWiringFactory.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use vd_engine_runtime::resolver_output_missing_field_handler::ResolverOutputMissingFieldHandler;
use vd_engine_runtime::resolver_output_context::ResolverOutputContext;

// Kotlin line 22
pub struct ViaductWiringFactory {
    coroutine_interop: CoroutineInterop,
}

impl ViaductWiringFactory {
    pub fn new(coroutine_interop: CoroutineInterop) -> Self {
        Self { coroutine_interop }
    }

    pub fn get_default_data_fetcher(&self, environment: FieldWiringEnvironment) -> DataFetcher<KotlinAny> {
        return todo!("translate CallExpression at Kotlin line 31");
    }

    fn report_if_missing(&self, environment: DataFetchingEnvironment, source: Sync, field_name: String) -> Option<DataFetcherResult<Option<KotlinAny>>> {
        let output_context = environment.get_local_context_for_type().unwrap_or_else(|| return None);
        let field_is_present = todo!("translate TryExpression at Kotlin line 59");
        return if field_is_present {
            None;
        } else {
            ResolverOutputMissingFieldHandler::report_missing_field(environment, source.type_.name, field_name, output_context);
        };
    }

    async fn report_if_missing(&self, environment: DataFetchingEnvironment, source: EngineObjectData, field_name: String) -> Option<DataFetcherResult<Option<KotlinAny>>> {
        let output_context = environment.get_local_context_for_type().unwrap_or_else(|| return None);
        let field_is_present = todo!("translate TryExpression at Kotlin line 84");
        return if field_is_present {
            None;
        } else {
            ResolverOutputMissingFieldHandler::report_missing_field(environment, source.type_.name, field_name, output_context);
        };
    }

    pub fn provides_type_resolver(&self, environment: InterfaceWiringEnvironment) -> bool { true }

    pub fn get_type_resolver(&self, environment: InterfaceWiringEnvironment) -> Inferred { todo!("translate CallExpression at Kotlin line 106") }

    pub fn provides_type_resolver(&self, environment: UnionWiringEnvironment) -> bool { true }

    pub fn get_type_resolver(&self, environment: UnionWiringEnvironment) -> Inferred { todo!("translate CallExpression at Kotlin line 118") }
}

pub struct ViaductWiringFactory_Companion {

}

impl ViaductWiringFactory_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn build_runtime_wiring(&self, coroutine_interop: CoroutineInterop) -> RuntimeWiring {
        return RuntimeWiring::new_runtime_wiring()::wiring_factory(ViaductWiringFactory::new(coroutine_interop))::build();
    }
}
