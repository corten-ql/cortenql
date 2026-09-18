// Draft only. Source core/engine/wiring/src/main/kotlin/viaduct/engine/EngineConfiguration.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use vd_engine_api::field_selectivity_provider::FieldSelectivityProvider;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use vd_engine_runtime::default_coroutine_interop::DefaultCoroutineInterop;
use vd_engine_runtime::tenant_name_resolver::TenantNameResolver;
use vd_engine_runtime::viaduct_data_fetcher_exception_handler::ViaductDataFetcherExceptionHandler;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 24
#[derive(Debug, Clone, PartialEq)]
pub struct EngineConfiguration {
    pub coroutine_interop: CoroutineInterop,
// REVIEW excluded engine selector:     pub flag_manager: FlagManager,
    pub airbnb_bypass_policy_check_during_completion: bool,
    pub resolver_error_reporter: ErrorReporter,
    pub resolver_error_builder: ResolverErrorBuilder,
    pub data_fetcher_exception_handler: DataFetcherExceptionHandler,
    pub meter_registry: Option<MeterRegistry>,
    pub additional_instrumentation: Option<Instrumentation>,
    pub chain_instrumentation_with_defaults: bool,
    pub resolver_instrumentation: ViaductResolverInstrumentation,
    pub field_selectivity_provider: FieldSelectivityProvider,
    pub global_id_codec: GlobalIDCodec,
    pub tenant_name_resolver: TenantNameResolver,
    pub materialized_field_value_reader: MaterializedFieldValueReader,
    pub engine2_resolver_registry_factory: Engine2ResolverRegistryFactory,
}

impl EngineConfiguration {
// REVIEW excluded engine selector:     pub fn new(coroutine_interop: CoroutineInterop, flag_manager: FlagManager, airbnb_bypass_policy_check_during_completion: bool, resolver_error_reporter: ErrorReporter, resolver_error_builder: ResolverErrorBuilder, data_fetcher_exception_handler: DataFetcherExceptionHandler, meter_registry: Option<MeterRegistry>, additional_instrumentation: Option<Instrumentation>, chain_instrumentation_with_defaults: bool, resolver_instrumentation: ViaductResolverInstrumentation, field_selectivity_provider: FieldSelectivityProvider, global_id_codec: GlobalIDCodec, tenant_name_resolver: TenantNameResolver, materialized_field_value_reader: MaterializedFieldValueReader, engine2_resolver_registry_factory: Engine2ResolverRegistryFactory) -> Self {
// REVIEW excluded engine selector:         Self { coroutine_interop, flag_manager, airbnb_bypass_policy_check_during_completion, resolver_error_reporter, resolver_error_builder, data_fetcher_exception_handler, meter_registry, additional_instrumentation, chain_instrumentation_with_defaults, resolver_instrumentation, field_selectivity_provider, global_id_codec, tenant_name_resolver, materialized_field_value_reader, engine2_resolver_registry_factory }
    }
}

pub struct EngineConfiguration_Companion {
    pub default: Inferred,
}

impl EngineConfiguration_Companion {
    pub fn new() -> Self {
        Self { default: EngineConfiguration::new() }
    }
}
