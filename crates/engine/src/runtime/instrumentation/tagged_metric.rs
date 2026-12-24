//! An instrumentation that records how long things take.
//!
//! [`TaggedMetricInstrumentation`] starts a timer at the beginning of a request, of an operation and of the resolver of
//! a field, and records the duration as a histogram when the step completes. A cancelled step is not
//! recorded.
use std::sync::Arc;
use std::time::Instant;

use cortenql_errors::throwable::Throwable;
use futures_util::future::FutureExt;
use metrics::{Key, Label, Level, Metadata};

use crate::api::engine_value::EngineValue;
use crate::api::execution_result::ExecutionResult;
use crate::api::ExecutionInput;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::{Call, Instrumentation, Observation, Observer, ResolverCall};
use crate::runtime::query_plan::cached::MeterRegistry;
use crate::runtime::value::Outcome;

/// The histogram of whole requests, from the text to the result.
pub const EXECUTION_METER_NAME: &str = "cortenql.execution";
/// The histogram of the execution of valid operations.
pub const OPERATION_METER_NAME: &str = "cortenql.operation";
/// The histogram of the resolvers of fields.
pub const FIELD_METER_NAME: &str = "cortenql.field";

/// The metadata of all three histograms: this module, at info level.
static METADATA: Metadata<'static> = Metadata::new(module_path!(), Level::INFO, Some(module_path!()));

/// Measures how long requests, operations and fields take, in seconds.
///
/// Upstream asks for the percentiles 50, 75, 90 and 95. Here, that is up to the recorder.
pub struct TaggedMetricInstrumentation {
    /// The recorder that the histograms are registered with.
    pub meter_registry: MeterRegistry,
}
impl TaggedMetricInstrumentation {
    /// Starts a timer for the histogram `name`.
    ///
    /// The labels are `operation_name` and `field`, where they are known. `is_success` decides the `success` label of
    /// a step that did not fail.
    fn timer<T>(
        &self,
        name: &'static str,
        operation_name: Option<&str>,
        field: Option<String>,
        is_success: fn(&T) -> bool,
    ) -> Timer<T> {
        let operation_name = operation_name.map(|name| Label::new("operation_name", name.to_owned()));
        let labels = operation_name.into_iter().chain(field.map(|field| Label::new("field", field))).collect();
        let registry = self.meter_registry.clone();
        Timer { registry, start: Instant::now(), name, labels, is_success }
    }
}

/// Records the time since it was created, when the step completes.
///
/// The `success` label is `true` only if the step returned a value that `is_success` accepts.
struct Timer<T> {
    registry: MeterRegistry,
    start: Instant,
    name: &'static str,
    labels: Vec<Label>,
    is_success: fn(&T) -> bool,
}
impl<T> Observer<T> for Timer<T> {
    fn on_completed(&self, result: Result<&T, &Throwable>) -> Outcome<()> {
        let duration = self.start.elapsed();
        let success = result.is_ok_and(self.is_success);
        let mut labels = self.labels.clone();
        labels.push(Label::new("success", success.to_string()));
        self.registry.register_histogram(&Key::from_parts(self.name, labels), &METADATA).record(duration);
        Ok(())
    }
}

/// A result counts as a success if it has no errors.
fn has_no_errors(result: &ExecutionResult) -> bool {
    result.errors.is_empty()
}

impl Instrumentation for TaggedMetricInstrumentation {
    fn observes_fields(&self) -> bool {
        false
    }
    /// Times the request. It succeeds if the result has no errors.
    fn begin_execution(&self, input: &ExecutionInput) -> Outcome<Observation<ExecutionResult>> {
        Ok(Some(Arc::new(self.timer(EXECUTION_METER_NAME, input.operation_name(), None, has_no_errors))))
    }
    /// Times the operation. It succeeds if the result has no errors.
    fn begin_execute_operation(&self, parameters: &ExecutionParameters) -> Outcome<Observation<ExecutionResult>> {
        let operation_name = parameters.constants.operation.operation_name.as_deref();
        Ok(Some(Arc::new(self.timer(OPERATION_METER_NAME, operation_name, None, has_no_errors))))
    }
    /// Times the resolver of a field. It succeeds unless it fails.
    fn around_resolver<'a>(&'a self, resolver: ResolverCall<'a>, call: Call<'a, EngineValue>) -> Call<'a, EngineValue> {
        let Some((type_name, field_name)) = resolver.coordinate else { return call };
        async move {
            let field = format!("{type_name}.{field_name}");
            let timer = self.timer(FIELD_METER_NAME, resolver.operation_name, Some(field), |_| true);
            let result = call.await;
            timer.on_completed(result.as_ref())?;
            result
        }
        .boxed()
    }
}
