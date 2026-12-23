//! An instrumentation that records how long things take.
//!
//! [`TaggedMetricInstrumentation`] starts a timer at the beginning of a request, of an operation and of the fetch of a
//! field with a resolver, and records the duration as a histogram when the step completes. A cancelled step is not
//! recorded.
use std::sync::Arc;
use std::time::Instant;

use apollo_compiler::ast::Type;
use cortenql_errors::throwable::Throwable;
use metrics::{Key, Label, Level, Metadata};

use crate::api::engine_value::EngineValue;
use crate::api::execution_result::ExecutionResult;
use crate::api::ExecutionInput;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::{Instrumentation, Observation, Observer};
use crate::runtime::query_plan::cached::MeterRegistry;
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;
use crate::runtime::value::Outcome;

/// The histogram of whole requests, from the text to the result.
pub const EXECUTION_METER_NAME: &str = "cortenql.execution";
/// The histogram of the execution of valid operations.
pub const OPERATION_METER_NAME: &str = "cortenql.operation";
/// The histogram of field fetches: of fields with a resolver, or of every field.
pub const FIELD_METER_NAME: &str = "cortenql.field";

/// The metadata of all three histograms: this module, at info level.
static METADATA: Metadata<'static> = Metadata::new(module_path!(), Level::INFO, Some(module_path!()));

/// Measures how long requests, operations and fields take, in seconds.
///
/// Upstream asks for the percentiles 50, 75, 90 and 95. Here, that is up to the recorder.
pub struct TaggedMetricInstrumentation {
    /// The recorder that the histograms are registered with.
    pub meter_registry: MeterRegistry,
    /// Whether fields without a resolver are timed too. Reading them takes no time worth knowing, but timing them does:
    /// the engine cannot write them straight into the response then.
    pub times_every_field: bool,
}
impl TaggedMetricInstrumentation {
    /// Starts a timer for the histogram `name`.
    ///
    /// The labels are `operation_name` and `field`, where they are known. `is_success` decides the `success` label of
    /// a step that did not fail.
    fn start<T: 'static>(
        &self,
        name: &'static str,
        operation_name: Option<&str>,
        field: Option<String>,
        is_success: fn(&T) -> bool,
    ) -> Observation<T> {
        let operation_name = operation_name.map(|name| Label::new("operation_name", name.to_owned()));
        let labels = operation_name.into_iter().chain(field.map(|field| Label::new("field", field))).collect();
        let registry = self.meter_registry.clone();
        Some(Arc::new(Timer { registry, start: Instant::now(), name, labels, is_success }))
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
        self.times_every_field
    }
    /// Times the request. It succeeds if the result has no errors.
    fn begin_execution(&self, input: &ExecutionInput) -> Outcome<Observation<ExecutionResult>> {
        Ok(self.start(EXECUTION_METER_NAME, input.operation_name(), None, has_no_errors))
    }
    /// Times the operation. It succeeds if the result has no errors.
    fn begin_execute_operation(&self, parameters: &ExecutionParameters) -> Outcome<Observation<ExecutionResult>> {
        let operation_name = parameters.constants.operation.operation_name.as_deref();
        Ok(self.start(OPERATION_METER_NAME, operation_name, None, has_no_errors))
    }
    /// Times the fetch of a field, if it has a resolver or if every field is timed. It succeeds unless the fetch fails.
    ///
    /// The `field` label is `Type.field` if the type of the parent step is a nullable object type, and the field
    /// name alone otherwise, for example below a field that cannot be null.
    fn begin_field_fetching(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Observation<EngineValue>> {
        let parameters = &environment.parameters;
        let field_name = environment.field.field_name();
        // Some fields without a resolver are fetched like those with one. They would only be some of all.
        let registry = &parameters.request.dispatcher_registry;
        let object_type = &parameters.step_info.object_type()?.name;
        if !self.times_every_field && registry.field_resolver(object_type, field_name).is_none() {
            return Ok(None);
        }
        // Like upstream, this leaves out the type if the object is in a field that cannot be null.
        let field = match parameters.step_info.parent.as_ref().map(|parent| &parent.ty) {
            Some(Type::Named(name)) if parameters.schema().schema().get_object(name).is_some() => {
                format!("{name}.{field_name}")
            }
            _ => field_name.to_string(),
        };
        let operation_name = parameters.constants.operation.operation_name.as_deref();
        Ok(self.start(FIELD_METER_NAME, operation_name, Some(field), |_| true))
    }
}
