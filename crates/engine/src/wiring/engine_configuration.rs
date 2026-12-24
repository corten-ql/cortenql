//! The settings and hooks of an engine. The service fills them in from its builder.
use std::sync::Arc;

use crate::api::error_reporter::{ErrorReporter, NoopErrorReporter};
use crate::api::global_id_codec::GlobalIDCodec;
use crate::api::global_id_codec_default::GlobalIDCodecDefault;
use crate::api::resolver_error_builder::NoopResolverErrorBuilder;
use crate::api::resolver_instrumentation::{CortenQLResolverInstrumentation, DefaultResolverInstrumentation};
use crate::runtime::instrumentation::{Instrumentation, NoInstrumentation};
use crate::runtime::mat::MatSettings;
use crate::runtime::query_plan::cached::{MeterRegistry, DEFAULT_MAXIMUM_BYTES};
use crate::runtime::resolvers::exception_handler::{CortenQLDataFetcherExceptionHandler, DataFetcherExceptionHandler};
use crate::wiring::query_limits::QueryLimits;

/// What all engines of a service share. Upstream reads the `*_enabled` settings from a flag manager.
#[derive(Clone)]
pub struct EngineConfiguration {
    /// Whether a selected field that a resolver did not return is an error of the response. It is reported
    /// either way.
    pub missing_field_errors_enabled: bool,
    /// For selective resolvers.
    pub mat: MatSettings,
    /// Told about fields that are missing from the output of a resolver.
    pub resolver_error_reporter: Arc<dyn ErrorReporter>,
    /// Turns the failure of a field into the errors of the response. The default reports nothing and
    /// lets no error builder change the errors.
    pub data_fetcher_exception_handler: Arc<dyn DataFetcherExceptionHandler>,
    /// For the cache of query plans, and for the time that requests, operations and fields with a resolver take.
    pub meter_registry: Option<MeterRegistry>,
    /// About how much memory the cache of query plans may take, in bytes.
    pub query_plan_cache_bytes: u64,
    /// What the queries of clients may ask for.
    pub query_limits: QueryLimits,
    /// Whether `meter_registry` also gets the time of fields without a resolver. This is slow for large responses.
    pub metrics_for_every_field: bool,
    /// Several can be combined with `ChainedInstrumentation`.
    pub instrumentation: Arc<dyn Instrumentation>,
    /// Observes resolvers. The default does nothing.
    pub resolver_instrumentation: Arc<dyn CortenQLResolverInstrumentation>,
    /// Shared by all module APIs, so they can read each other's IDs. The default is the standard format.
    pub global_id_codec: Arc<dyn GlobalIDCodec>,
    /// What a test wants to see or change.
    #[cfg(test)]
    pub probe: crate::runtime::execution::probe::Probe,
}
impl Default for EngineConfiguration {
    fn default() -> Self {
        Self {
            missing_field_errors_enabled: false,
            mat: MatSettings::default(),
            resolver_error_reporter: Arc::new(NoopErrorReporter),
            data_fetcher_exception_handler: Arc::new(CortenQLDataFetcherExceptionHandler {
                error_reporter: Arc::new(NoopErrorReporter),
                error_builder: Arc::new(NoopResolverErrorBuilder),
            }),
            meter_registry: None,
            query_plan_cache_bytes: DEFAULT_MAXIMUM_BYTES,
            query_limits: QueryLimits::default(),
            metrics_for_every_field: false,
            instrumentation: Arc::new(NoInstrumentation),
            resolver_instrumentation: Arc::new(DefaultResolverInstrumentation),
            global_id_codec: Arc::new(GlobalIDCodecDefault),
            #[cfg(test)]
            probe: Default::default(),
        }
    }
}
