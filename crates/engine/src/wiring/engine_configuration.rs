//! The settings and hooks of an engine. The service fills them in from its builder.
use std::sync::Arc;

use crate::api::error_reporter::{ErrorReporter, NoopErrorReporter};
use crate::api::global_id_codec::GlobalIDCodec;
use crate::api::global_id_codec_default::GlobalIDCodecDefault;
use crate::api::resolver_error_builder::NoopResolverErrorBuilder;
use crate::api::resolver_instrumentation::{CortenQLResolverInstrumentation, DefaultResolverInstrumentation};
use crate::runtime::instrumentation::{Instrumentation, NoInstrumentation};
use crate::runtime::mat::MatSettings;
use crate::runtime::query_plan::cached::MeterRegistry;
use crate::runtime::resolvers::exception_handler::{CortenQLDataFetcherExceptionHandler, DataFetcherExceptionHandler};
use crate::runtime::resolvers::resolver_data_fetcher::{NoTenantNames, TenantNameResolver};

/// What all engines of a service share. Upstream reads the `*_enabled` settings from a flag manager.
#[derive(Clone)]
pub struct EngineConfiguration {
    /// Lets `@bypassPolicyCheck` in a query turn off access checks. Off unless a migration needs it.
    pub bypass_policy_check_directive_enabled: bool,
    /// Whether a selected field that a resolver did not return is an error of the response. It is reported
    /// either way.
    pub missing_field_errors_enabled: bool,
    /// Turns off the rule that a field only keeps the child plans that were made for it.
    pub field_rss_origin_filtering_kill_switch_enabled: bool,
    /// For selective resolvers.
    pub mat: MatSettings,
    /// Told about fields that are missing from the output of a resolver.
    pub resolver_error_reporter: Arc<dyn ErrorReporter>,
    /// Turns the failure of a field into the errors of the response. The default reports nothing and
    /// lets no error builder change the errors.
    pub data_fetcher_exception_handler: Arc<dyn DataFetcherExceptionHandler>,
    /// For the cache of query plans, and for the time that requests, operations and fields take.
    pub meter_registry: Option<MeterRegistry>,
    /// Several can be combined with `ChainedInstrumentation`.
    pub instrumentation: Arc<dyn Instrumentation>,
    /// Observes resolvers. The default does nothing.
    pub resolver_instrumentation: Arc<dyn CortenQLResolverInstrumentation>,
    /// Shared by all tenant APIs, so they can read each other's IDs. The default is the standard format.
    pub global_id_codec: Arc<dyn GlobalIDCodec>,
    /// Finds the tenant that owns a field. The default knows no tenants.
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
            data_fetcher_exception_handler: Arc::new(CortenQLDataFetcherExceptionHandler {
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
