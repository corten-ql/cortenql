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

use crate::api::graphql_error::GraphQLError;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::runtime::exceptions::{FieldCompletionException, NonNullableFieldWasNullException};
use crate::runtime::execution::collect_fields::CollectedFields;
use crate::runtime::execution::field_completer::{complete_group, CompletedValue};
use crate::runtime::execution::field_helpers::internal_error;
use crate::runtime::execution::parameters::{ExecutionParameters, PlanParameters};
use crate::runtime::incremental::defer::{DeferUsageSet, DeliveryGroups};
use crate::runtime::value::Outcome;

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
            group.ok_or_else(|| internal_error(format!("Missing delivery group for defer usage {usage:?}")))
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
async fn complete(parameters: Arc<ExecutionParameters>, fields: Arc<CollectedFields>) -> Outcome<ExecutionGroupResult> {
    // Errors are delivered together with the data that they are about.
    let plan = PlanParameters { error_accumulator: Arc::default(), ..PlanParameters::clone(&parameters.plan) };
    let parameters = parameters.with_plan(plan);
    let completed = async { complete_group(&parameters, &fields)?.wait().await }.await;
    to_result(completed, parameters.plan.error_accumulator.to_vec())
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
        Ok(_) => Err(internal_error("Expected an object for an execution group")),
        Err(failure) if is_reported(&failure) && !errors.is_empty() => Ok(ExecutionGroupResult::failed(errors)),
        Err(failure) => Err(failure),
    }
}
