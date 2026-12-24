//! Hooks into the execution of a request. Upstream: `ViaductModernGJInstrumentation`.
//!
//! [`Instrumentation`] follows a request: parsing, validation, the operation, objects, fields, access checks,
//! resolvers and incremental delivery. A `begin_*` method returns an [`Observation`], whose [`Observer`] is told when
//! the step has dispatched its work and when it is complete. An `instrument_*` method replaces a value, such as the
//! input, the result or a data fetcher. An `around_*` method gets a call and returns the call that is made instead.
//! [`chained::ChainedInstrumentation`] combines several, and `tagged_metric` is one that records timings.
//!
//! Every hook has a default that does nothing, and a hook that returns `Err` fails the step that it observes.
pub mod chained;
pub(crate) mod tagged_metric;

use std::sync::Arc;

use apollo_compiler::ast::Document;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::Value as JsonValue;

use crate::api::checker_executor::CheckerType;
use crate::api::checker_result::CheckerResult;
use crate::api::engine_value::EngineValue;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_result::{ExecutionResult, IncrementalUpdate, PendingEntry};
use crate::api::graphql_error::GraphQLError;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::result_path::ResultPath;
use crate::api::ExecutionInput;
use crate::runtime::execution::field_resolution_result::FieldResolutionResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::resolvers::data_fetcher::{DataFetcher, DataFetchingEnvironment};
use crate::runtime::value::Outcome;

/// Observes one step of the execution. graphql-java: `InstrumentationContext`.
pub trait Observer<T>: Send + Sync {
    /// The step has started everything it can. It may still wait for something.
    fn on_dispatched(&self) -> Outcome<()> {
        Ok(())
    }
    /// Called once, but not if the request is cancelled. A failure fails the step.
    fn on_completed(&self, _result: Result<&T, &Throwable>) -> Outcome<()> {
        Ok(())
    }
}

/// Observes what is delivered to the client of a request that allows incremental delivery.
pub trait IncrementalObserver: Send + Sync {
    /// Nothing is pending if the result is complete.
    fn on_initial_result(&self, _result: &ExecutionResult, _pending: &[PendingEntry]) {}
    /// A later part of the result is delivered.
    fn on_update(&self, _update: &IncrementalUpdate) {}
    /// Called once, after all work has stopped. Also if the request is cancelled, with a cancellation.
    fn on_completed(&self, _failure: Option<&Throwable>) {}
}

/// `None` does not observe anything.
pub type Observation<T> = Option<Arc<dyn Observer<T>>>;

/// Tells the observer, if there is one, that the step has started everything it can.
pub fn dispatched<T>(observation: &Observation<T>) -> Outcome<()> {
    observation.as_ref().map_or(Ok(()), |observer| observer.on_dispatched())
}
/// Tells the observer, if there is one, how the step ended.
pub fn completed<T>(observation: &Observation<T>, result: Result<&T, &Throwable>) -> Outcome<()> {
    observation.as_ref().map_or(Ok(()), |observer| observer.on_completed(result))
}

/// Runs an access check.
pub type AccessCheck = Box<dyn FnOnce() -> BoxFuture<'static, Outcome<CheckerResult>> + Send>;

/// What an access check is for.
pub struct AccessCheckParameters {
    /// The field that is checked, or whose value is checked.
    pub environment: Arc<DataFetchingEnvironment>,
    /// Whether the check is of the field or of the type of its value.
    pub checker_type: CheckerType,
}

/// What a node is fetched for.
pub struct NodeFetchingParameters {
    /// Who the plan that needs the node runs for. Usually `None` for the operation of a client.
    pub required_by: Option<ExecutionAttribution>,
    /// The node resolver of the type, if there is one.
    pub resolver_metadata: Option<ResolverMetadata>,
}

/// A call that an instrumentation can do something before and after. Nothing happens until it is awaited.
pub type Call<'a, T> = BoxFuture<'a, Outcome<T>>;

/// The resolver that is called.
#[derive(Debug, Clone, Copy)]
pub struct ResolverCall<'a> {
    /// Its name and module, and whether it resolves a field or a node.
    pub metadata: &'a ResolverMetadata,
    /// The type and the name of the field. `None` for a node resolver.
    pub coordinate: Option<(&'a str, &'a str)>,
    /// Where the value goes in the response. `None` for a node resolver.
    pub path: Option<&'a ResultPath>,
    /// The name of the operation, if the client gave it one.
    pub operation_name: Option<&'a str>,
}

/// By default, nothing is observed.
pub trait Instrumentation: Send + Sync {
    /// The instrumentation for a request, if it is another one than this. Upstream keeps the state of
    /// a request apart. Here, an instrumentation with state is created for each request.
    fn for_request(&self, _input: &ExecutionInput) -> Outcome<Option<Arc<dyn Instrumentation>>> {
        Ok(None)
    }
    /// Whether the hooks for objects, fields and data fetchers have to be called for each object and field.
    ///
    /// Return false if this has none of `begin_fetch_object`, `begin_complete_object`, `begin_field_*` and
    /// `instrument_data_fetcher`. Then the engine writes fields that it only reads from memory straight into the
    /// response, which is much faster, and does not call these hooks for them.
    fn observes_fields(&self) -> bool {
        true
    }
    /// The input that is executed instead of this one.
    fn instrument_execution_input(&self, input: ExecutionInput) -> Outcome<ExecutionInput> {
        Ok(input)
    }
    /// A request is executed, from its text to its result.
    fn begin_execution(&self, _input: &ExecutionInput) -> Outcome<Observation<ExecutionResult>> {
        Ok(None)
    }
    /// The text is parsed. Not called if the document is known already.
    fn begin_parse(&self, _input: &ExecutionInput) -> Outcome<Observation<Arc<Document>>> {
        Ok(None)
    }
    /// A document that could be parsed is validated.
    fn begin_validation(
        &self,
        _input: &ExecutionInput,
        _document: &Arc<Document>,
    ) -> Outcome<Observation<Vec<GraphQLError>>> {
        Ok(None)
    }
    /// A valid operation is executed. These are the parameters of its root.
    fn begin_execute_operation(&self, _parameters: &ExecutionParameters) -> Outcome<Observation<ExecutionResult>> {
        Ok(None)
    }
    /// The result that the client gets instead of this one.
    fn instrument_execution_result<'a>(
        &'a self,
        result: ExecutionResult,
        _input: &'a ExecutionInput,
    ) -> BoxFuture<'a, Outcome<ExecutionResult>> {
        std::future::ready(Ok(result)).boxed()
    }
    /// An operation is executed for a client that allows incremental delivery. These are the
    /// parameters of its root.
    fn begin_incremental_execution(
        &self,
        _parameters: &ExecutionParameters,
    ) -> Outcome<Option<Arc<dyn IncrementalObserver>>> {
        Ok(None)
    }
    /// What is delivered instead of this part of an incremental result. The first part is called with
    /// the parameters of the root, the later ones with those of the object that they belong to.
    fn instrument_execution_group_result(
        &self,
        result: ExecutionResult,
        _parameters: &ExecutionParameters,
    ) -> Outcome<ExecutionResult> {
        Ok(result)
    }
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
    /// The response for a field with a list value is made. Each item has its own completion.
    fn begin_field_list_completion(&self, _parameters: &ExecutionParameters) -> Outcome<Observation<JsonValue>> {
        Ok(None)
    }
    /// A node or another lazy object is resolved.
    fn begin_node_fetching(&self, _parameters: &NodeFetchingParameters) -> Outcome<Observation<()>> {
        Ok(None)
    }
    /// A resolver is called for one object, or for one node. Other objects of a batch have calls of their own.
    ///
    /// The value of a node resolver is an object, and has to stay one.
    fn around_resolver<'a>(
        &'a self,
        _resolver: ResolverCall<'a>,
        call: Call<'a, EngineValue>,
    ) -> Call<'a, EngineValue> {
        call
    }
    /// The data fetcher that runs instead of this one. Called for each field, right before it is fetched.
    fn instrument_data_fetcher(
        &self,
        fetcher: Arc<dyn DataFetcher>,
        _environment: &Arc<DataFetchingEnvironment>,
    ) -> Outcome<Arc<dyn DataFetcher>> {
        Ok(fetcher)
    }
    /// The access check that runs instead of this one. Called once for each check, before it starts.
    fn instrument_access_check(&self, check: AccessCheck, _parameters: &AccessCheckParameters) -> Outcome<AccessCheck> {
        Ok(check)
    }
}

/// Observes nothing and changes nothing.
pub struct NoInstrumentation;
impl Instrumentation for NoInstrumentation {
    fn observes_fields(&self) -> bool {
        false
    }
}
