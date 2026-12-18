use std::sync::Arc;
use std::time::Instant;

use apollo_compiler::ast::Type;
use metrics::{Key, Label, Level, Metadata};
use viaduct_errors::throwable::Throwable;

use crate::api::engine_value::EngineValue;
use crate::api::execution_result::ExecutionResult;
use crate::api::ExecutionInput;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::{Instrumentation, Observation, Observer};
use crate::runtime::query_plan::cached::MeterRegistry;
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;

pub const EXECUTION_METER_NAME: &str = "viaduct.execution";
pub const OPERATION_METER_NAME: &str = "viaduct.operation";
pub const FIELD_METER_NAME: &str = "viaduct.field";

static METADATA: Metadata<'static> = Metadata::new(module_path!(), Level::INFO, Some(module_path!()));

/// Measures how long requests, operations and fields take, in seconds.
///
/// Upstream asks for the percentiles 50, 75, 90 and 95. Here, that is up to the recorder.
pub struct TaggedMetricInstrumentation {
    pub meter_registry: MeterRegistry,
}
impl TaggedMetricInstrumentation {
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

fn has_no_errors(result: &ExecutionResult) -> bool {
    result.errors.is_empty()
}

impl Instrumentation for TaggedMetricInstrumentation {
    fn begin_execution(&self, input: &ExecutionInput) -> Outcome<Observation<ExecutionResult>> {
        Ok(self.start(EXECUTION_METER_NAME, input.operation_name(), None, has_no_errors))
    }
    fn begin_execute_operation(&self, parameters: &ExecutionParameters) -> Outcome<Observation<ExecutionResult>> {
        let operation_name = parameters.constants.operation.operation_name.as_deref();
        Ok(self.start(OPERATION_METER_NAME, operation_name, None, has_no_errors))
    }
    fn begin_field_fetching(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Observation<EngineValue>> {
        let parameters = &environment.parameters;
        let field_name = environment.field.field_name();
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
