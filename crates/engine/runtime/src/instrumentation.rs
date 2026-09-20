//! Hooks into the execution of a request. Upstream: `ViaductModernGJInstrumentation`.
use std::sync::Arc;

use futures_util::future::BoxFuture;
use serde_json::Value as JsonValue;
use vd_engine_api::checker_executor::CheckerType;
use vd_engine_api::checker_metadata::CheckerMetadata;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_shared_deferred::deferred::Outcome;
use vd_shared_errors::throwable::Throwable;

use crate::data_fetcher::{DataFetcher, DataFetchingEnvironment};
use crate::execution_parameters::ExecutionParameters;
use crate::field_resolution_result::FieldResolutionResult;

/// Observes one step of the execution. graphql-java: `InstrumentationContext`.
pub trait Observer<T>: Send + Sync {
    /// The step has started everything it can. It may still wait for something.
    fn on_dispatched(&self) -> Outcome<()> {
        Ok(())
    }
    /// Called once. A failure fails the step.
    fn on_completed(&self, _result: Result<&T, &Throwable>) -> Outcome<()> {
        Ok(())
    }
}

/// `None` does not observe anything.
pub type Observation<T> = Option<Arc<dyn Observer<T>>>;

pub(crate) fn dispatched<T>(observation: &Observation<T>) -> Outcome<()> {
    observation.as_ref().map_or(Ok(()), |observer| observer.on_dispatched())
}
pub(crate) fn completed<T>(observation: &Observation<T>, result: Result<&T, &Throwable>) -> Outcome<()> {
    observation.as_ref().map_or(Ok(()), |observer| observer.on_completed(result))
}

/// Runs an access check.
pub type AccessCheck = Box<dyn FnOnce() -> BoxFuture<'static, Outcome<CheckerResult>> + Send>;

pub struct AccessCheckParameters {
    pub environment: Arc<DataFetchingEnvironment>,
    pub checker_type: CheckerType,
    pub metadata: Option<CheckerMetadata>,
}

pub struct NodeFetchingParameters {
    pub required_by: Option<ExecutionAttribution>,
    pub resolver_metadata: Option<ResolverMetadata>,
}

/// By default, nothing is observed. Upstream keeps the state of a request apart. Here, an
/// instrumentation with state is created for each request.
pub trait Instrumentation: Send + Sync {
    /// All fields of an object are fetched.
    fn begin_fetch_object(&self, _parameters: &ExecutionParameters) -> Outcome<Observation<()>> {
        Ok(None)
    }
    /// The response for an object is made.
    fn begin_complete_object(&self, _parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        Ok(None)
    }
    /// A field is fetched, or its result is taken from an earlier fetch.
    fn begin_field_execution(
        &self,
        _parameters: &ExecutionParameters,
    ) -> Outcome<Observation<Arc<FieldResolutionResult>>> {
        Ok(None)
    }
    /// The data fetcher of a field runs, along with its access checks.
    fn begin_field_fetching(&self, _environment: &Arc<DataFetchingEnvironment>) -> Outcome<Observation<EngineValue>> {
        Ok(None)
    }
    /// The response for a field is made.
    fn begin_field_completion(&self, _parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        Ok(None)
    }
    fn begin_field_list_completion(&self, _parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        Ok(None)
    }
    /// A node or another lazy object is resolved.
    fn begin_node_fetching(&self, _parameters: &NodeFetchingParameters) -> Outcome<Observation<()>> {
        Ok(None)
    }
    fn instrument_data_fetcher(
        &self,
        fetcher: Arc<dyn DataFetcher>,
        _environment: &Arc<DataFetchingEnvironment>,
    ) -> Outcome<Arc<dyn DataFetcher>> {
        Ok(fetcher)
    }
    fn instrument_access_check(
        &self,
        check: AccessCheck,
        _parameters: &AccessCheckParameters,
    ) -> Outcome<AccessCheck> {
        Ok(check)
    }
}

pub struct NoInstrumentation;
impl Instrumentation for NoInstrumentation {}
