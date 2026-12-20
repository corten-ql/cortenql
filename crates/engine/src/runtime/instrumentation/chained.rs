//! Combines instrumentations. Upstream: `OptimizedChainedInstrumentation` and
//! `ConditionallyEnabledInstrumentation`.
//!
//! [`ChainedInstrumentation`] calls a list of instrumentations in order: observers are notified in that order,
//! and each `instrument_*` hook gets what the one before it returned. [`ConditionalInstrumentation`] switches one
//! instrumentation on or off for each request.
use std::sync::Arc;

use apollo_compiler::ast::Document;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::Value as JsonValue;

use crate::api::engine_value::EngineValue;
use crate::api::execution_result::{ExecutionResult, IncrementalUpdate, PendingEntry};
use crate::api::graphql_error::GraphQLError;
use crate::api::shadow_field_execution::ShadowFieldExecutionComparison;
use crate::api::ExecutionInput;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::field_resolution_result::FieldResolutionResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::{
    AccessCheck, AccessCheckParameters, IncrementalObserver, Instrumentation, NoInstrumentation,
    NodeFetchingParameters, Observation, Observer,
};
use crate::runtime::resolvers::data_fetcher::{DataFetcher, DataFetchingEnvironment};

/// An instrumentation that can be shared between requests.
type SharedInstrumentation = Arc<dyn Instrumentation>;

/// Calls all instrumentations, in their order.
pub struct ChainedInstrumentation(Vec<SharedInstrumentation>);
impl ChainedInstrumentation {
    /// One instrumentation that stands for all of them.
    ///
    /// An empty list gives one that does nothing, and a single instrumentation is returned as it is.
    pub fn of(mut instrumentations: Vec<SharedInstrumentation>) -> SharedInstrumentation {
        match instrumentations.len() {
            0 => Arc::new(NoInstrumentation),
            1 => instrumentations.remove(0),
            _ => Arc::new(Self(instrumentations)),
        }
    }

    /// Calls `begin` on each instrumentation and combines the observers that they return.
    ///
    /// `None` if none observes, the observer itself if there is exactly one, and a chain otherwise. Stops at the
    /// first instrumentation that fails.
    fn observe<T: 'static>(
        &self,
        begin: impl Fn(&dyn Instrumentation) -> Outcome<Observation<T>>,
    ) -> Outcome<Observation<T>> {
        let mut first = None;
        let mut all = Vec::new();
        for instrumentation in &self.0 {
            let Some(observer) = begin(&**instrumentation)? else { continue };
            match first {
                None if all.is_empty() => first = Some(observer),
                _ => {
                    all.extend(first.take());
                    all.push(observer);
                }
            }
        }
        Ok(first.or_else(|| (!all.is_empty()).then(|| Arc::new(ChainedObserver(all)) as _)))
    }
}

/// Notifies several observers in order. A failure of one keeps the next ones from being called.
struct ChainedObserver<T>(Vec<Arc<dyn Observer<T>>>);
impl<T> Observer<T> for ChainedObserver<T> {
    fn on_dispatched(&self) -> Outcome<()> {
        self.0.iter().try_for_each(|observer| observer.on_dispatched())
    }
    fn on_completed(&self, result: Result<&T, &Throwable>) -> Outcome<()> {
        self.0.iter().try_for_each(|observer| observer.on_completed(result))
    }
}

/// Notifies several incremental observers in order.
struct ChainedIncrementalObserver(Vec<Arc<dyn IncrementalObserver>>);
impl IncrementalObserver for ChainedIncrementalObserver {
    fn on_initial_result(&self, result: &ExecutionResult, pending: &[PendingEntry]) {
        self.0.iter().for_each(|observer| observer.on_initial_result(result, pending));
    }
    fn on_update(&self, update: &IncrementalUpdate) {
        self.0.iter().for_each(|observer| observer.on_update(update));
    }
    fn on_completed(&self, failure: Option<&Throwable>) {
        self.0.iter().for_each(|observer| observer.on_completed(failure));
    }
}

impl Instrumentation for ChainedInstrumentation {
    /// Asks each instrumentation for its instance for the request.
    ///
    /// `None` if all of them are used as they are. Otherwise a new chain of the instances, with the shared
    /// instrumentation in the place of each one that returned `None`.
    fn for_request(&self, input: &ExecutionInput) -> Outcome<Option<SharedInstrumentation>> {
        let for_request: Vec<_> = self.0.iter().map(|each| each.for_request(input)).collect::<Outcome<_>>()?;
        if for_request.iter().all(Option::is_none) {
            return Ok(None);
        }
        let all = self.0.iter().zip(for_request).map(|(shared, own)| own.unwrap_or_else(|| shared.clone()));
        Ok(Some(Self::of(all.collect())))
    }
    fn instrument_execution_input(&self, input: ExecutionInput) -> Outcome<ExecutionInput> {
        self.0.iter().try_fold(input, |input, each| each.instrument_execution_input(input))
    }
    fn begin_execution(&self, input: &ExecutionInput) -> Outcome<Observation<ExecutionResult>> {
        self.observe(|each| each.begin_execution(input))
    }
    fn begin_parse(&self, input: &ExecutionInput) -> Outcome<Observation<Arc<Document>>> {
        self.observe(|each| each.begin_parse(input))
    }
    fn begin_validation(
        &self,
        input: &ExecutionInput,
        document: &Arc<Document>,
    ) -> Outcome<Observation<Vec<GraphQLError>>> {
        self.observe(|each| each.begin_validation(input, document))
    }
    fn begin_execute_operation(&self, parameters: &ExecutionParameters) -> Outcome<Observation<ExecutionResult>> {
        self.observe(|each| each.begin_execute_operation(parameters))
    }
    fn instrument_execution_result<'a>(
        &'a self,
        mut result: ExecutionResult,
        input: &'a ExecutionInput,
    ) -> BoxFuture<'a, Outcome<ExecutionResult>> {
        async move {
            for each in &self.0 {
                result = each.instrument_execution_result(result, input).await?;
            }
            Ok(result)
        }
        .boxed()
    }
    fn begin_incremental_execution(
        &self,
        parameters: &ExecutionParameters,
    ) -> Outcome<Option<Arc<dyn IncrementalObserver>>> {
        let observers = self.0.iter().map(|each| each.begin_incremental_execution(parameters));
        let observers: Vec<_> = observers.collect::<Outcome<Vec<_>>>()?.into_iter().flatten().collect();
        if observers.is_empty() {
            return Ok(None);
        }
        Ok(Some(Arc::new(ChainedIncrementalObserver(observers))))
    }
    fn instrument_execution_group_result(
        &self,
        result: ExecutionResult,
        parameters: &ExecutionParameters,
    ) -> Outcome<ExecutionResult> {
        self.0.iter().try_fold(result, |result, each| each.instrument_execution_group_result(result, parameters))
    }
    fn begin_fetch_object(&self, parameters: &ExecutionParameters) -> Outcome<Observation<()>> {
        self.observe(|each| each.begin_fetch_object(parameters))
    }
    fn begin_complete_object(&self, parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        self.observe(|each| each.begin_complete_object(parameters))
    }
    fn begin_field_execution(
        &self,
        parameters: &ExecutionParameters,
    ) -> Outcome<Observation<Arc<FieldResolutionResult>>> {
        self.observe(|each| each.begin_field_execution(parameters))
    }
    /// Combines the comparisons that the instrumentations ask for into one.
    fn request_shadow_field_execution(
        &self,
        parameters: &ExecutionParameters,
    ) -> Outcome<Option<Arc<dyn ShadowFieldExecutionComparison>>> {
        let requested = self.0.iter().map(|each| each.request_shadow_field_execution(parameters));
        let requested: Vec<_> = requested.collect::<Outcome<_>>()?;
        Ok(<dyn ShadowFieldExecutionComparison>::combine(requested.into_iter().flatten().collect()))
    }
    fn begin_field_fetching(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Observation<EngineValue>> {
        self.observe(|each| each.begin_field_fetching(environment))
    }
    fn begin_field_completion(&self, parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        self.observe(|each| each.begin_field_completion(parameters))
    }
    fn begin_field_list_completion(&self, parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        self.observe(|each| each.begin_field_list_completion(parameters))
    }
    fn begin_node_fetching(&self, parameters: &NodeFetchingParameters) -> Outcome<Observation<()>> {
        self.observe(|each| each.begin_node_fetching(parameters))
    }
    fn instrument_data_fetcher(
        &self,
        fetcher: Arc<dyn DataFetcher>,
        environment: &Arc<DataFetchingEnvironment>,
    ) -> Outcome<Arc<dyn DataFetcher>> {
        self.0.iter().try_fold(fetcher, |fetcher, each| each.instrument_data_fetcher(fetcher, environment))
    }
    fn instrument_access_check(&self, check: AccessCheck, parameters: &AccessCheckParameters) -> Outcome<AccessCheck> {
        self.0.iter().try_fold(check, |check, each| each.instrument_access_check(check, parameters))
    }
}

/// Uses the instrumentation only for some requests, which is decided once for each.
pub struct ConditionalInstrumentation<F> {
    /// The instrumentation to use for the requests that are enabled.
    pub instrumentation: SharedInstrumentation,
    /// Decides for a request. A failure fails the request.
    pub is_enabled: F,
}
impl<F: Fn(&ExecutionInput) -> Outcome<bool> + Send + Sync> Instrumentation for ConditionalInstrumentation<F> {
    /// The wrapped instrumentation (or its own instance for the request) if the request is enabled.
    ///
    /// `None` otherwise, which leaves this one in place: it has no hooks of its own, so nothing is observed.
    fn for_request(&self, input: &ExecutionInput) -> Outcome<Option<SharedInstrumentation>> {
        if !(self.is_enabled)(input)? {
            return Ok(None);
        }
        let own = self.instrumentation.for_request(input)?;
        Ok(Some(own.unwrap_or_else(|| self.instrumentation.clone())))
    }
}
