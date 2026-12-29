//! Runs a subscription: one execution starts it, and then each event is executed as a request of its own.
//!
//! So an event has new data loaders and sees new data, and the access checks run again for it. The document is
//! parsed and validated only once.
use std::sync::Arc;

use cortenql_errors::types::result_of_module_call_async;
use futures_util::future::FutureExt;
use futures_util::stream::{self, StreamExt};

use crate::api::event_source::Events;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::ExecutionInput;
use crate::runtime::execution::subscription::SubscriptionStep;
use crate::runtime::instrumentation::Instrumentation;
use crate::runtime::value::Outcome;
use crate::wiring::standard_engine::{Operation, StandardEngine};

/// A subscription that started. Dropping it ends the stream of its resolver.
struct Subscription {
    engine: StandardEngine,
    input: ExecutionInput,
    operation: Operation,
    events: Events,
}

impl StandardEngine {
    /// Calls the resolver of the subscription. Gives an ordinary result with the errors if that did not succeed, or if
    /// the instrumentation refused the operation.
    pub(super) async fn start_subscription(
        &self,
        input: &ExecutionInput,
        instrumentation: &Arc<dyn Instrumentation>,
        operation: Operation,
    ) -> Outcome<EngineExecutionResult> {
        let step = SubscriptionStep::start();
        let result = self.execute_document(input, instrumentation, &operation, false, Some(step.clone())).await?;
        let is_refused = !result.result().errors.is_empty();
        let Some(events) = step.take_events().filter(|_| !is_refused) else { return Ok(result) };
        let subscription = Subscription { engine: self.clone(), input: input.clone(), operation, events };
        let results = stream::unfold(Some(subscription), |subscription| async { subscription?.next().await });
        Ok(EngineExecutionResult::Subscription(results.boxed()))
    }
}

impl Subscription {
    /// Waits for the next event and executes the operation for it. Gives itself back unless that was the last one.
    async fn next(mut self) -> Option<(Outcome<ExecutionResult>, Option<Self>)> {
        // Polling the stream runs module code outside the call that started the subscription.
        // A panic ends the stream just like a failed event, so we never poll it again.
        let next = async { self.events.next().await.transpose() };
        let step = SubscriptionStep::event(result_of_module_call_async(next).await.transpose()?);
        let result = execute_event(&self.engine, &self.input, &self.operation, step.clone()).await;
        let goes_on = result.is_ok() && !step.is_last();
        Some((result, goes_on.then_some(self)))
    }
}

/// Executes the operation for one event, within the instrumentation, as for a request.
async fn execute_event(
    engine: &StandardEngine,
    input: &ExecutionInput,
    operation: &Operation,
    step: Arc<SubscriptionStep>,
) -> Outcome<ExecutionResult> {
    let instrumentation = engine.instrumentation_for(input)?;
    let execute = |input: ExecutionInput| {
        let instrumentation = &instrumentation;
        async move { engine.execute_document(&input, instrumentation, operation, false, Some(step)).await }.boxed()
    };
    let result = instrumentation.around_request(input.clone(), Box::new(execute)).await?;
    Ok(result.result().clone())
}
