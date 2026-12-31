//! An instrumentation that records how long things take.
//!
//! [`TaggedMetricInstrumentation`] measures each request, each operation and each resolver of a field, and records the
//! duration as a histogram when it is over. What is cancelled is not recorded.
use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use futures_util::future::FutureExt;
use metrics::{Key, Label, Level, Metadata, Recorder};

use crate::api::engine_value::EngineValue;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::ExecutionInput;
use crate::runtime::instrumentation::{Call, ExecuteRequest, Instrumentation, OperationCall, ResolverCall};

/// Where the application keeps its metrics.
pub type MetricsRecorder = Arc<dyn Recorder + Send + Sync>;

/// The histogram of whole requests, from the text to the result.
pub const EXECUTION_METER_NAME: &str = "cortenql.execution";
/// The histogram of the execution of valid operations.
pub const OPERATION_METER_NAME: &str = "cortenql.operation";
/// The histogram of the resolvers of fields.
pub const FIELD_METER_NAME: &str = "cortenql.field";

/// How many names of operations get metrics of their own.
const MAX_OPERATION_NAMES: usize = 500;
/// The longest name of an operation, in bytes, that gets metrics of its own.
const MAX_NAME_LENGTH: usize = 200;
/// The label for all other operations. It cannot be the name of one, because of the brackets.
const OTHER_OPERATIONS: &str = "(other)";

/// The metadata of all three histograms: this module, at info level.
static METADATA: Metadata<'static> = Metadata::new(module_path!(), Level::INFO, Some(module_path!()));

/// Measures how long requests, operations and fields take, in seconds.
///
/// Clients choose the names of their operations, and recorders keep each metric until the process ends. So only the
/// first 500 names have metrics of their own, and all others share `(other)`.
///
/// Upstream asks for the percentiles 50, 75, 90 and 95. Here, that is up to the recorder.
pub struct TaggedMetricInstrumentation {
    /// The recorder that the histograms are registered with.
    metrics_recorder: MetricsRecorder,
    /// The names of operations that have metrics of their own.
    operation_names: Mutex<HashSet<String>>,
}
impl TaggedMetricInstrumentation {
    /// Records to `metrics_recorder`.
    pub fn new(metrics_recorder: MetricsRecorder) -> Self {
        Self { metrics_recorder, operation_names: Mutex::default() }
    }

    /// The label for an operation with this name.
    fn operation_label(&self, name: &str) -> Label {
        let mut names = self.operation_names.lock().unwrap_or_else(PoisonError::into_inner);
        let is_new = !names.contains(name);
        if is_new && (names.len() >= MAX_OPERATION_NAMES || name.len() > MAX_NAME_LENGTH) {
            return Label::new("operation_name", OTHER_OPERATIONS);
        }
        if is_new {
            names.insert(name.to_owned());
        }
        Label::new("operation_name", name.to_owned())
    }

    /// Starts a timer for the histogram `name`.
    ///
    /// The labels are `operation_name` and `field`, where they are known.
    fn timer(&self, name: &'static str, operation_name: Option<&str>, field: Option<String>) -> Timer {
        let operation_name = operation_name.map(|name| self.operation_label(name));
        let labels = operation_name.into_iter().chain(field.map(|field| Label::new("field", field))).collect();
        Timer { registry: self.metrics_recorder.clone(), start: Instant::now(), name, labels }
    }
}

/// Knows the time since it was created.
struct Timer {
    registry: MetricsRecorder,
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
        let timer = self.timer(EXECUTION_METER_NAME, input.operation_name.as_deref(), None);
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
        let Some(coordinate) = resolver.coordinate else { return call };
        async move {
            let timer = self.timer(FIELD_METER_NAME, resolver.operation_name, Some(coordinate.to_string()));
            let result = call.await;
            timer.record(result.is_ok());
            result
        }
        .boxed()
    }
}
