//! Hooks into the execution of a request. Upstream: `ViaductModernGJInstrumentation`.
//!
//! [`Instrumentation`] follows a request, its operation and the resolvers that it calls. A `begin_*` method returns an
//! [`Observation`], whose [`Observer`] is told when the step has dispatched its work and when it is complete. An
//! `instrument_*` method replaces the input or the result. An `around_*` method gets a call and returns the call that is
//! made instead.
//! [`chained::ChainedInstrumentation`] combines several, and `tagged_metric` is one that records timings.
//!
//! Every hook has a default that does nothing, and a hook that returns `Err` fails the step that it observes.
pub mod chained;
pub(crate) mod tagged_metric;

use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::engine_value::EngineValue;
use crate::api::execution_result::ExecutionResult;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::result_path::ResultPath;
use crate::api::ExecutionInput;
use crate::runtime::execution::parameters::ExecutionParameters;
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
    /// The input that is executed instead of this one.
    fn instrument_execution_input(&self, input: ExecutionInput) -> Outcome<ExecutionInput> {
        Ok(input)
    }
    /// A request is executed, from its text to its result.
    fn begin_execution(&self, _input: &ExecutionInput) -> Outcome<Observation<ExecutionResult>> {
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
}

/// Observes nothing and changes nothing.
pub struct NoInstrumentation;
impl Instrumentation for NoInstrumentation {}
