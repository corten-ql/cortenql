//! An instrumentation that records how long things take.
//!
//! [`TaggedMetricInstrumentation`] measures each request, each operation and each resolver of a field, and records the
//! duration as a histogram when it is over. What is cancelled is not recorded.
use std::time::Instant;

use futures_util::future::FutureExt;
use metrics::{Key, Label, Level, Metadata};

use crate::api::engine_value::EngineValue;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::ExecutionInput;
use crate::runtime::instrumentation::{Call, ExecuteRequest, Instrumentation, OperationCall, ResolverCall};
use crate::runtime::query_plan::cached::MeterRegistry;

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
    /// The labels are `operation_name` and `field`, where they are known.
    fn timer(&self, name: &'static str, operation_name: Option<&str>, field: Option<String>) -> Timer {
        let operation_name = operation_name.map(|name| Label::new("operation_name", name.to_owned()));
        let labels = operation_name.into_iter().chain(field.map(|field| Label::new("field", field))).collect();
        Timer { registry: self.meter_registry.clone(), start: Instant::now(), name, labels }
    }
}

/// Knows the time since it was created.
struct Timer {
    registry: MeterRegistry,
    start: Instant,
    name: &'static str,
    labels: Vec<Label>,
}
impl Timer {
    /// Records the time, with whether the step was a `success`.
    fn record(mut self, success: bool) {
        self.labels.push(Label::new("success", success.to_string()));
        let key = Key::from_parts(self.name, self.labels);
        self.registry.register_histogram(&key, &METADATA).record(self.start.elapsed());
    }
}

impl Instrumentation for TaggedMetricInstrumentation {
    /// Times the request. It succeeds if the result has no errors.
    fn around_request<'a>(
        &'a self,
        input: ExecutionInput,
        execute: ExecuteRequest<'a>,
    ) -> Call<'a, EngineExecutionResult> {
        let timer = self.timer(EXECUTION_METER_NAME, input.operation_name(), None);
        async move {
            let result = execute(input).await;
            timer.record(result.as_ref().is_ok_and(|result| result.result().errors.is_empty()));
            result
        }
        .boxed()
    }
    /// Times the operation. It succeeds if the result has no errors.
    fn around_operation<'a>(
        &'a self,
        operation: OperationCall<'a>,
        call: Call<'a, ExecutionResult>,
    ) -> Call<'a, ExecutionResult> {
        async move {
            let timer = self.timer(OPERATION_METER_NAME, operation.name, None);
            let result = call.await;
            timer.record(result.as_ref().is_ok_and(|result| result.errors.is_empty()));
            result
        }
        .boxed()
    }
    /// Times the resolver of a field. It succeeds unless it fails.
    fn around_resolver<'a>(&'a self, resolver: ResolverCall<'a>, call: Call<'a, EngineValue>) -> Call<'a, EngineValue> {
        let Some((type_name, field_name)) = resolver.coordinate else { return call };
        async move {
            let field = format!("{type_name}.{field_name}");
            let timer = self.timer(FIELD_METER_NAME, resolver.operation_name, Some(field));
            let result = call.await;
            timer.record(result.is_ok());
            result
        }
        .boxed()
    }
}
