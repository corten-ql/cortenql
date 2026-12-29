//! The settings and hooks of an engine. The service fills them in from its builder.
use std::sync::Arc;
use std::time::Duration;

use crate::api::error_reporter::{ErrorReporter, NoopErrorReporter};
use crate::api::global_id_codec::GlobalIDCodec;
use crate::api::global_id_codec_default::GlobalIDCodecDefault;
use crate::api::resolver_error_builder::NoopResolverErrorBuilder;
use crate::runtime::instrumentation::{Instrumentation, NoInstrumentation};
use crate::runtime::query_plan::cache::{self, MetricsRecorder};
use crate::runtime::resolvers::exception_handler::{CortenQLDataFetcherExceptionHandler, DataFetcherExceptionHandler};
use crate::wiring::document_cache;
use crate::wiring::query_limits::QueryLimits;

/// What all engines of a service share. Upstream reads the `*_enabled` settings from a flag manager.
#[derive(Clone)]
pub struct EngineConfiguration {
    /// Whether a selected field that a resolver did not return is an error of the response. It is reported
    /// either way.
    pub missing_field_errors_enabled: bool,
    /// Whether the response has the whole failure of a field, also what is not for clients. For development.
    pub error_details_enabled: bool,
    /// Told about fields that are missing from the output of a resolver.
    pub resolver_error_reporter: Arc<dyn ErrorReporter>,
    /// Turns the failure of a field into the errors of the response. The default reports nothing and
    /// lets no error builder change the errors.
    pub data_fetcher_exception_handler: Arc<dyn DataFetcherExceptionHandler>,
    /// For the cache of query plans, and for the time that requests, operations and fields with a resolver take.
    pub metrics_recorder: Option<MetricsRecorder>,
    /// About how much memory the cache of documents of each engine may take, in bytes.
    pub document_cache_bytes: u64,
    /// About how much memory the cache of query plans may take, in bytes.
    pub query_plan_cache_bytes: u64,
    /// What the queries of clients may ask for.
    pub query_limits: QueryLimits,
    /// How long a request can take. A subscription can take this long to start, and for each of its events. `None` is
    /// for a runtime without timers.
    pub request_timeout: Option<Duration>,
    /// Several can be combined with `ChainedInstrumentation`.
    pub instrumentation: Arc<dyn Instrumentation>,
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
            error_details_enabled: false,
            resolver_error_reporter: Arc::new(NoopErrorReporter),
            data_fetcher_exception_handler: Arc::new(CortenQLDataFetcherExceptionHandler {
                error_reporter: Arc::new(NoopErrorReporter),
                error_builder: Arc::new(NoopResolverErrorBuilder),
            }),
            metrics_recorder: None,
            document_cache_bytes: document_cache::DEFAULT_MAXIMUM_BYTES,
            query_plan_cache_bytes: cache::DEFAULT_MAXIMUM_BYTES,
            query_limits: QueryLimits::default(),
            request_timeout: Some(Duration::from_secs(30)),
            instrumentation: Arc::new(NoInstrumentation),
            global_id_codec: Arc::new(GlobalIDCodecDefault),
            #[cfg(test)]
            probe: Default::default(),
        }
    }
}
