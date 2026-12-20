//! Executes a field a second time next to the first, if an instrumentation asks for it. Nothing that
//! goes wrong here affects the response.
//!
//! `field_resolver` calls `start_if_requested` for every field that it fetches. The second execution
//! runs in the background on a fork of the request state, with its own results, errors and scope. When
//! both executions are done, the comparison that the instrumentation returned gets both outcomes.
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;

use crate::api::shadow_field_execution::{ShadowFieldExecutionComparison, ShadowFieldExecutionResults, ShadowOutcome};
use crate::deferred::deferred::Outcome;
use crate::deferred::deferred_extensions::FatalCompletionCancellationException;
use crate::logging::logger;
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::context::{Release, RequestState};
use crate::runtime::execution::field_helpers::illegal_state;
use crate::runtime::execution::field_resolver::{is_mutation_or_subscription_field, raw_result, resolve_shallow_field};
use crate::runtime::execution::object_engine_result::SlotValue;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::execution::request_scope::RequestScope;
use crate::runtime::value::Value;

/// Names the logger of this module.
struct ShadowExecution;

/// Asks the instrumentation whether to execute the current field a second time, and starts that in
/// the background if so. `production` is the field as the response uses it.
///
/// Fields of mutations and subscriptions are never executed twice; such a request is logged and
/// ignored. Only a cancellation is returned as `Err`; other failures are logged.
pub(crate) fn start_if_requested(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    production: &Value<SlotValue>,
) -> Outcome<()> {
    let comparison = match parameters.constants.instrumentation.request_shadow_field_execution(parameters) {
        Ok(Some(comparison)) => comparison,
        Ok(None) => return Ok(()),
        Err(failure) if failure.is_cancellation() => return Err(failure),
        Err(failure) => {
            let path = parameters.path();
            logger::<ShadowExecution>().warn(format!("Failed to request shadow field execution for {path}: {failure}"));
            return Ok(());
        }
    };
    if is_mutation_or_subscription_field(parameters)? {
        let type_name = &parameters.step_info.object_type()?.name;
        let field_name = field.field_name();
        let message = "Ignoring shadow field execution request for unsupported field";
        logger::<ShadowExecution>().warn(format!("{message} {type_name}.{field_name}"));
        return Ok(());
    }

    let (parameters, field, production) = (parameters.clone(), field.clone(), production.clone());
    parameters.scope().clone().launch(async move {
        let path = parameters.path().clone();
        let scope = parameters.scope().clone();
        let execution = scope.run_isolated(|scope| run(parameters, field, production, comparison, scope));
        match execution.await {
            Err(failure) if failure.is_cancellation() && !is_fatal(&failure) => Err(failure),
            Err(failure) => {
                let message = "Unexpected failure while executing shadow field at";
                logger::<ShadowExecution>().error(format!("{message} {path}: {failure:?}"));
                Ok(())
            }
            Ok(()) => Ok(()),
        }
    });
    Ok(())
}

/// Executes the field on a fork of the request, waits for both executions and compares them. The fork
/// is released at the end. A failure of the comparison is logged, unless it is a cancellation.
async fn run(
    parameters: Arc<ExecutionParameters>,
    field: Arc<CollectedField>,
    production: Value<SlotValue>,
    comparison: Arc<dyn ShadowFieldExecutionComparison>,
    scope: RequestScope,
) -> Outcome<()> {
    let request = Arc::new(parameters.request.fork());
    let _release = Release(request.clone());
    let shadow = execute(&parameters, &field, request, scope).await;
    let results = ShadowFieldExecutionResults { production: outcome_of(Ok(production)).await, shadow };
    match comparison.compare(&results) {
        Err(failure) if !failure.is_cancellation() => {
            let path = parameters.path();
            logger::<ShadowExecution>().warn(format!("Shadow field execution comparison failed for {path}: {failure}"));
            Ok(())
        }
        result => result,
    }
}

/// The second execution of the field: its resolver runs again, but nothing below the field is fetched.
/// Gives a failed outcome if the field has no resolver.
async fn execute(
    parameters: &Arc<ExecutionParameters>,
    field: &Arc<CollectedField>,
    request: Arc<RequestState>,
    scope: RequestScope,
) -> ShadowOutcome {
    let start = || {
        let type_name = &parameters.step_info.object_type()?.name;
        let field_name = field.field_name();
        if request.dispatcher_registry.field_resolver(type_name, field_name).is_none() {
            return Err(illegal_state(format!("No registered field resolver exists for {type_name}.{field_name}")));
        }
        resolve_shallow_field(&parameters.for_shadow_execution(request, scope)?, field)
    };
    outcome_of(start()).await
}

/// Waits for a field and gives its value as the resolver returned it, with the GraphQL errors of the
/// field, or the failure.
async fn outcome_of(field: Outcome<Value<SlotValue>>) -> ShadowOutcome {
    let result = match field {
        Ok(field) => field.wait().await.and_then(raw_result),
        Err(failure) => Err(failure),
    };
    match result {
        Ok(result) => {
            ShadowOutcome { raw_value: Ok(result.original_source.clone()), graphql_errors: result.errors.clone() }
        }
        Err(failure) => ShadowOutcome { raw_value: Err(failure), graphql_errors: Vec::new() },
    }
}

/// Whether the cancellation comes from a panic.
fn is_fatal(cancellation: &Throwable) -> bool {
    std::iter::successors(Some(cancellation), |failure| failure.throwable_cause())
        .take_while(|failure| failure.is_cancellation())
        .any(|failure| failure.is::<FatalCompletionCancellationException>())
}
