use std::sync::Arc;

use vd_engine_api::viaduct_resolver_instrumentation::{DefaultResolverInstrumentation, ViaductResolverInstrumentation};
use vd_engine_runtime::data_fetcher_exception_handler::{
    DataFetcherExceptionHandler, ViaductDataFetcherExceptionHandler,
};
use vd_engine_runtime::instrumentation::{Instrumentation, NoInstrumentation};
use vd_engine_runtime::mat::MatSettings;
use vd_engine_runtime::query_plan::cached::MeterRegistry;
use vd_engine_runtime::resolver_data_fetcher::{NoTenantNames, TenantNameResolver};
use vd_service_api::error_reporter::{ErrorReporter, NoopErrorReporter};
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use vd_service_api::resolver_error_builder::NoopResolverErrorBuilder;

/// What all engines of a service share. Upstream reads the `*_enabled` settings from a flag manager.
#[derive(Clone)]
pub struct EngineConfiguration {
    /// Lets `@bypassPolicyCheck` in a query turn off access checks. Off unless a migration needs it.
    pub bypass_policy_check_directive_enabled: bool,
    pub missing_field_errors_enabled: bool,
    pub field_rss_origin_filtering_kill_switch_enabled: bool,
    /// For selective resolvers.
    pub mat: MatSettings,
    /// Told about fields that are missing from the output of a resolver.
    pub resolver_error_reporter: Arc<dyn ErrorReporter>,
    pub data_fetcher_exception_handler: Arc<dyn DataFetcherExceptionHandler>,
    /// For the cache of query plans, and for the time that requests, operations and fields take.
    pub meter_registry: Option<MeterRegistry>,
    /// Several can be combined with `ChainedInstrumentation`.
    pub instrumentation: Arc<dyn Instrumentation>,
    pub resolver_instrumentation: Arc<dyn ViaductResolverInstrumentation>,
    pub global_id_codec: Arc<dyn GlobalIDCodec>,
    pub tenant_name_resolver: Arc<dyn TenantNameResolver>,
}
impl Default for EngineConfiguration {
    fn default() -> Self {
        Self {
            bypass_policy_check_directive_enabled: false,
            missing_field_errors_enabled: false,
            field_rss_origin_filtering_kill_switch_enabled: false,
            mat: MatSettings::default(),
            resolver_error_reporter: Arc::new(NoopErrorReporter),
            data_fetcher_exception_handler: Arc::new(ViaductDataFetcherExceptionHandler {
                error_reporter: Arc::new(NoopErrorReporter),
                error_builder: Arc::new(NoopResolverErrorBuilder),
            }),
            meter_registry: None,
            instrumentation: Arc::new(NoInstrumentation),
            resolver_instrumentation: Arc::new(DefaultResolverInstrumentation),
            global_id_codec: Arc::new(GlobalIDCodecDefault),
            tenant_name_resolver: Arc::new(NoTenantNames),
        }
    }
}
