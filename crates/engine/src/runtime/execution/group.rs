//! Parts of an object that are completed on their own, because `@defer` delivers them later
//! (section 6.5.2 of the incremental delivery proposal).
//!
//! `field_completer` completes the fields of the current delivery group and calls `execution_groups` for
//! the rest. That gives one `ExecutionGroupTask` per set of groups, which nobody runs yet. The tasks travel
//! up with the completed values as `Work`, and `runtime::incremental::delivery` runs them after the first
//! result. Running a task completes its fields into an `ExecutionGroupResult`, which can have more work.
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::Value as JsonValue;

use crate::api::execution_result::ExecutionResult;
use crate::api::graphql_error::{ErrorClassification, GraphQLError};
use crate::api::resolver_error::PathSegment;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::deferred::deferred::Outcome;
use crate::logging::logger;
use crate::runtime::exceptions::{
    unwrap_concurrency_wrappers, FieldCompletionException, NonNullableFieldWasNullException,
};
use crate::runtime::execution::collect_fields::CollectedFields;
use crate::runtime::execution::field_completer::{complete_group, CompletedValue};
use crate::runtime::execution::field_helpers::illegal_state;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::incremental::defer::{DeferUsageSet, DeliveryGroups};

/// What is left to complete, in the order that it was found. Upstream also lists the groups, which
/// are those of the tasks.
pub type Work = Vec<Arc<ExecutionGroupTask>>;

/// Completes the fields of a task. Can be called more than once.
type Run = dyn Fn() -> BoxFuture<'static, Outcome<ExecutionGroupResult>> + Send + Sync;

/// Completes some fields of one object, when it is run. Several groups can need the same fields. Then
/// they share the task, and the result is delivered once.
pub struct ExecutionGroupTask {
    /// The delivery groups that need the fields of this task.
    pub groups: DeliveryGroups,
    /// Where the object is.
    pub path: ResultPath,
    /// Does the work.
    run: Box<Run>,
}
impl ExecutionGroupTask {
    /// A task for `groups` at `path`. `run` is not called before the task is run.
    pub fn new<F>(groups: DeliveryGroups, path: ResultPath, run: impl Fn() -> F + Send + Sync + 'static) -> Arc<Self>
    where
        F: Future<Output = Outcome<ExecutionGroupResult>> + Send + 'static,
    {
        Arc::new(Self { groups, path, run: Box::new(move || run().boxed()) })
    }
    /// Starts to complete the fields. Each call does the work again.
    pub fn run(&self) -> BoxFuture<'static, Outcome<ExecutionGroupResult>> {
        (self.run)()
    }
}
impl fmt::Debug for ExecutionGroupTask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExecutionGroupTask").field("groups", &self.groups).field("path", &self.path).finish()
    }
}

/// What running a task gives: the fields of one object, or the errors that made it null.
#[derive(Debug, Clone)]
pub struct ExecutionGroupResult {
    /// `None` if a failure reached the object. Then there are errors.
    pub data: Option<JsonMap>,
    /// The errors of these fields and of what is below them.
    pub errors: Vec<GraphQLError>,
    /// More deferred work, found while completing the fields.
    pub work: Work,
}
impl ExecutionGroupResult {
    /// A result with these parts.
    ///
    /// # Panics
    /// If there is neither data nor an error.
    pub fn new(data: Option<JsonMap>, errors: Vec<GraphQLError>, work: Work) -> Self {
        assert!(data.is_some() || !errors.is_empty(), "Failed execution groups must contain errors");
        Self { data, errors, work }
    }
    /// A result without data or work.
    fn failed(errors: Vec<GraphQLError>) -> Self {
        Self::new(None, errors, Work::new())
    }

    /// The result that the client gets, after the instrumentation had its say.
    ///
    /// Work below objects that the instrumentation removed from the data is dropped. Fails if the
    /// instrumentation fails, or if what it gives says that data is absent, or has neither data nor errors.
    pub(crate) fn instrumented(self, parameters: &ExecutionParameters) -> Outcome<Self> {
        let Self { data, errors, work } = self;
        // Only needed to find out what was removed.
        let original = if work.is_empty() { None } else { data.clone() };
        let result = ExecutionResult::new(data, errors);
        let result = parameters.constants.instrumentation.instrument_execution_group_result(result, parameters)?;
        if !result.is_data_present {
            return Err(illegal_state("Execution group results must contain data"));
        }
        if result.data.is_none() && result.errors.is_empty() {
            return Err(illegal_state("Failed execution groups must contain errors"));
        }
        let work = retain_for_data(work, original.as_ref(), result.data.as_ref(), parameters.path());
        Ok(Self::new(result.data, result.errors, work))
    }
}

/// The tasks for the fields of the current object that are not in the current group, one per entry of
/// `groups`. Fails if a `@defer` usage has no delivery group in the parameters.
pub(crate) fn execution_groups(
    parameters: &Arc<ExecutionParameters>,
    groups: Vec<(DeferUsageSet, CollectedFields)>,
) -> Outcome<Work> {
    let tasks = groups.into_iter().map(|(usages, fields)| {
        let groups = usages.iter().map(|usage| {
            let group = parameters.defer_map.get(usage).cloned();
            group.ok_or_else(|| illegal_state(format!("Missing delivery group for defer usage {usage:?}")))
        });
        let groups = groups.collect::<Outcome<DeliveryGroups>>()?;
        let parameters = Arc::new(ExecutionParameters { defer_usages: Arc::new(usages), ..(**parameters).clone() });
        let path = parameters.path().clone();
        let fields = Arc::new(fields);
        Ok(ExecutionGroupTask::new(groups, path, move || complete(parameters.clone(), fields.clone())))
    });
    tasks.collect()
}

/// Runs a task: completes `fields` on the object of the parameters, with errors of its own.
///
/// If the instrumentation of the result fails, the result has no data, and an internal error next to the
/// errors of the fields. A cancellation is passed on as an `Err`.
async fn complete(parameters: Arc<ExecutionParameters>, fields: Arc<CollectedFields>) -> Outcome<ExecutionGroupResult> {
    // Errors are delivered together with the data that they are about.
    let parameters =
        Arc::new(ExecutionParameters { error_accumulator: Arc::default(), ..ExecutionParameters::clone(&parameters) });
    let completed = async { complete_group(&parameters, &fields)?.wait().await }.await;
    let result = to_result(completed, parameters.error_accumulator.to_vec())?;
    let errors = result.errors.clone();
    result.instrumented(&parameters).or_else(|failure| {
        if unwrap_concurrency_wrappers(&failure).is_cancellation() {
            return Err(failure);
        }
        let path = parameters.path();
        let message = format!("Instrumentation of execution group at {path} failed: {failure:?}");
        logger::<ExecutionGroupTask>().error(message);
        let error = GraphQLError {
            path: Some(path.clone()),
            error_type: ErrorClassification::new("CORTENQL_INTERNAL_ENGINE_EXCEPTION"),
            ..GraphQLError::new("Instrumentation of execution group failed")
        };
        Ok(ExecutionGroupResult::failed(errors.into_iter().chain([error]).collect()))
    })
}

/// The result of a group whose fields completed to `completed`, with the errors that were collected.
///
/// A failure that is already among the errors (a null in a non-null field, or a failed completion) gives a
/// result without data. Any other failure, and a value that is not an object, is an `Err`.
pub(crate) fn to_result(
    completed: Outcome<CompletedValue>,
    errors: Vec<GraphQLError>,
) -> Outcome<ExecutionGroupResult> {
    let is_reported = |failure: &Throwable| {
        failure.is::<NonNullableFieldWasNullException>() || failure.is::<FieldCompletionException>()
    };
    match completed {
        Ok(CompletedValue { json: JsonValue::Object(data), work }) => {
            Ok(ExecutionGroupResult::new(Some(data), errors, work))
        }
        Ok(_) => Err(illegal_state("Expected an object for an execution group")),
        Err(failure) if is_reported(&failure) && !errors.is_empty() => Ok(ExecutionGroupResult::failed(errors)),
        Err(failure) => Err(failure),
    }
}

/// The work without what is below objects that instrumentation removed.
///
/// `original` is the data before instrumentation, `data` after it, both of the object at `path`. A task
/// stays if the object that it is for is still an object in `data`, or if it was in neither. Data at a path
/// that was never there can still come from another group. A task also loses the delivery groups whose
/// place was removed, and goes if none is left. Without `data`, there is no work.
pub(crate) fn retain_for_data(
    work: Work,
    original: Option<&JsonMap>,
    data: Option<&JsonMap>,
    path: &ResultPath,
) -> Work {
    let Some(data) = data else { return Work::new() };
    let prefix = path.to_vec();
    let survives = |target: &ResultPath| {
        let target = target.to_vec();
        let Some(below) = target.strip_prefix(&prefix[..]) else { return true };
        let Some((first, rest)) = below.split_first() else { return true };
        let PathSegment::Key(first) = first else { return false };
        let mut original = original.and_then(|original| original.get(first)).map_or(Child::Missing, Child::Value);
        let mut value = data.get(first).map_or(Child::Missing, Child::Value);
        for segment in rest {
            if matches!(value, Child::Missing) {
                break;
            }
            (original, value) = (original.child(segment), value.child(segment));
        }
        match value {
            Child::Missing => matches!(original, Child::Missing),
            value => matches!(value, Child::Value(JsonValue::Object(_))),
        }
    };
    let retained = work.into_iter().filter_map(|task| {
        if !survives(&task.path) {
            return None;
        }
        let groups: DeliveryGroups = task.groups.iter().filter(|group| survives(&group.path)).cloned().collect();
        match groups.len() {
            0 => None,
            count if count == task.groups.len() => Some(task),
            _ => Some(ExecutionGroupTask::new(groups, task.path.clone(), move || task.run())),
        }
    });
    retained.collect()
}

/// What is at a path in JSON data, for `retain_for_data`.
#[derive(Clone, Copy)]
enum Child<'a> {
    /// The value there.
    Value(&'a JsonValue),
    /// The object has no such field.
    Missing,
    /// There is no object or list that could have it.
    Nothing,
}
impl Child<'_> {
    /// One step further along a path.
    fn child(self, segment: &PathSegment) -> Self {
        match (self, segment) {
            (Self::Value(JsonValue::Object(fields)), PathSegment::Key(key)) => {
                fields.get(key).map_or(Self::Missing, Self::Value)
            }
            (Self::Value(JsonValue::Array(items)), PathSegment::Index(index)) => {
                items.get(*index).map_or(Self::Nothing, Self::Value)
            }
            _ => Self::Nothing,
        }
    }
}
