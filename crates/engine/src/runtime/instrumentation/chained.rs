//! Combines instrumentations. Upstream: `OptimizedChainedInstrumentation`.
//!
//! [`ChainedInstrumentation`] calls a list of instrumentations in order: observers are notified in that order,
//! and each `instrument_*` hook gets what the one before it returned.
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::engine_value::EngineValue;
use crate::api::execution_result::ExecutionResult;
use crate::api::ExecutionInput;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::{Call, Instrumentation, NoInstrumentation, Observation, Observer, ResolverCall};
use crate::runtime::value::Outcome;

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
    /// The first instrumentation is the outermost.
    fn around_resolver<'a>(&'a self, resolver: ResolverCall<'a>, call: Call<'a, EngineValue>) -> Call<'a, EngineValue> {
        self.0.iter().rev().fold(call, |call, each| each.around_resolver(resolver, call))
    }
}
