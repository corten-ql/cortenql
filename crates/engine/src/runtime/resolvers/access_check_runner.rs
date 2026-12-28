//! Runs the access checks of fields and types.
//!
//! A check is started when its field is resolved, and its result is stored next to the value of the field as a
//! [`CheckValue`]. The selections that a checker requires are read from the object results without their own
//! checks. Checks run in the request scope.
use std::sync::Arc;

use apollo_compiler::ast::Type;
use apollo_compiler::collections::IndexMap;
use apollo_compiler::schema::ExtendedType;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::checker_executor::CheckerType;
use crate::api::checker_result::CheckerResult;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::JsonMap;
use crate::runtime::execution::field_helpers::{internal_error, ResolvedVariables, VariableSource};
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldResolutionResult};
use crate::runtime::execution::field_resolver::launch_query_plan;
use crate::runtime::execution::object_engine_result::{LazyResolutionResult, ObjectEngineResult, SlotValue};
use crate::runtime::execution::parameters::{ChildQueryPlanTarget, ExecutionParameters, PlanParameters};
use crate::runtime::object_data::sync::Reader;
use crate::runtime::query_plan::flatten_index;
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;
use crate::runtime::resolvers::dispatcher::{CheckerDispatcher, EngineObjectDataFactory};
use crate::runtime::value::Outcome;
use crate::runtime::value::Value;

/// The result of a check, or null if there is nothing to check.
pub type CheckValue = Value<SlotValue>;

/// Whether the value is the ready null that stands for "no checker applies".
fn is_unchecked(check: &CheckValue) -> bool {
    matches!(check, Value::Ready(SlotValue::Null))
}

/// Starts the check of the current field, with the arguments of the field.
///
/// Returns a ready null if the field has no checker. Fails if the parameters are not for a field of an object type.
pub fn field_check(
    parameters: &Arc<ExecutionParameters>,
    environment: &Arc<DataFetchingEnvironment>,
) -> Outcome<CheckValue> {
    let (type_name, field_name) = (&parameters.step_info.object_type()?.name, environment.field.field_name());
    let Some(checker) = parameters.request.dispatcher_registry.field_checker(type_name, field_name) else {
        return Ok(Value::Ready(SlotValue::Null));
    };
    let result = &parameters.current_object_engine_result;
    let arguments = environment.shared_arguments().clone();
    let resolved = environment.resolved_variables();
    execute(parameters, environment, checker, result, arguments, resolved, CheckerType::Field)
}

/// Starts the check of the type of `object`, which the current field or one of its items resolved to.
///
/// Returns a ready null if the type has no checker. Otherwise the child plans that the checker requires on this
/// type are launched on `object` first, and the checker runs without arguments. The result does not
/// count if the object turns out to be null. Then there is nothing to guard, and the checker may have failed for that.
pub fn type_check(
    parameters: &Arc<ExecutionParameters>,
    environment: &Arc<DataFetchingEnvironment>,
    object: &ObjectEngineResult,
    field_result: &FieldResolutionResult,
) -> Outcome<CheckValue> {
    let object_type = object.object_type();
    let Some(checker) = parameters.request.dispatcher_registry.type_checker(&object_type.name) else {
        return Ok(Value::Ready(SlotValue::Null));
    };
    let plans = environment.field.field().field_type_child_plans.plans_for(&object_type.name)?;
    let mut parameters = parameters.clone();
    if !plans.is_empty() {
        let query_plan_index = parameters.plan.query_plan_index.layer(&flatten_index(plans.iter()));
        parameters =
            parameters.with_plan(PlanParameters { query_plan_index, ..PlanParameters::clone(&parameters.plan) });
    }
    // Not those of the field, which can have a list of objects.
    let resolved = Arc::default();
    for plan in plans.iter() {
        let target = ChildQueryPlanTarget::ResolvedFieldObjectResult {
            object_result: object.clone(),
            source: field_result.original_source.clone(),
        };
        launch_query_plan(&parameters, plan, target, &resolved, &[])?;
    }
    let check = execute(&parameters, environment, checker, object, Arc::default(), &resolved, CheckerType::Type)?;
    object.resolution().then(|state| {
        Ok(match state {
            Ok(LazyResolutionResult::Null) => Value::Ready(SlotValue::Checker(CheckerResult::Success)),
            _ => check,
        })
    })
}

/// Adds the check of the type that the field resolves to, and returns the combined check.
///
/// Only fields of a named (non-list) type are handled: items of lists are checked on their own. `field_check` is
/// returned unchanged if the type cannot have a checker, or the field failed or resolved to null. If both checks
/// exist, their results are combined once both are ready, the type result first. Fails if the field result is neither
/// an object nor null.
pub fn combine_with_type_check(
    parameters: &Arc<ExecutionParameters>,
    environment: &Arc<DataFetchingEnvironment>,
    field_check: CheckValue,
    field_type: &Type,
    field_result: impl FnOnce() -> Outcome<Value<Arc<FieldResolutionResult>>>,
) -> Outcome<CheckValue> {
    if !can_have_type_check(parameters, field_type) {
        return Ok(field_check);
    }
    let (parameters, environment) = (parameters.clone(), environment.clone());
    let scope = parameters.scope().clone();
    // What is read for another check is not checked for that one, so this waits until somebody else asks. Otherwise
    // a check that reads its own type would never end.
    let is_for_check = parameters.plan.query_plan.is_for_checker;
    let field_result = field_result()?;
    let field_result = if is_for_check { field_result.when_asked() } else { field_result };
    let check = field_result.then(move |result| {
        let Ok(result) = result else { return Ok(field_check) };
        let object = match &result.engine_result {
            EngineResult::Object(object) => object,
            EngineResult::Null => return Ok(field_check),
            other => {
                let message = format!("Expected engineResult to be instance of ObjectEngineResultImpl, got {other:?}");
                return Err(internal_error(message));
            }
        };
        let type_check = type_check(&parameters, &environment, object, &result)?;
        both_checks(field_check, type_check)
    })?;
    // The check starts when the object is there, also if nobody asks for the check yet.
    Ok(if is_for_check { check } else { scope.drive(check) })
}

/// Whether the value of a field can be an object whose type has a checker. Which type an interface or a union gives
/// is only known at runtime.
fn can_have_type_check(parameters: &ExecutionParameters, field_type: &Type) -> bool {
    let Type::Named(type_name) = field_type else { return false };
    match parameters.schema().schema().types.get(type_name) {
        Some(ExtendedType::Object(_)) => parameters.request.dispatcher_registry.type_checker(type_name).is_some(),
        Some(ExtendedType::Interface(_) | ExtendedType::Union(_)) => true,
        _ => false,
    }
}

/// One check that stands for both. If only one of them exists, it is that one.
fn both_checks(field_check: CheckValue, type_check: CheckValue) -> Outcome<CheckValue> {
    if is_unchecked(&type_check) {
        return Ok(field_check);
    }
    if is_unchecked(&field_check) {
        return Ok(type_check);
    }
    field_check.and_then(|field_result| {
        type_check.map(move |type_result| match (type_result, field_result) {
            (SlotValue::Checker(type_result), SlotValue::Checker(field_result)) => {
                Ok(SlotValue::Checker(type_result.combine(&field_result)))
            }
            _ => Err(internal_error("Expected non-null field and type checker results")),
        })
    })
}

/// Builds the data factories for the required selections of `checker`, and starts it in the request scope.
///
/// `object` is the result that selections on the parent are read from: the parent object for a field check, the
/// resolved object for a type check. The returned value completes with `SlotValue::Checker`.
fn execute(
    parameters: &Arc<ExecutionParameters>,
    environment: &Arc<DataFetchingEnvironment>,
    checker: &Arc<CheckerDispatcher>,
    object: &ObjectEngineResult,
    arguments: Arc<JsonMap>,
    resolved: &Arc<ResolvedVariables>,
    checker_type: CheckerType,
) -> Outcome<CheckValue> {
    let mut context = parameters.engine_execution_context();
    context.field_path = Some(environment.parameters.path().clone());
    let source = VariableSource {
        context: context.clone(),
        arguments: arguments.clone(),
        current_result: object.clone(),
        query_result: parameters.plan.query_engine_result.clone(),
        resolved: resolved.clone(),
    };
    let required = checker.required_selection_sets().iter().map(|(key, required)| {
        let (source, required) = (source.clone(), required.clone());
        let data: Arc<dyn EngineObjectDataFactory> = Arc::new(CheckerData { source, required });
        (key.clone(), data)
    });
    let object_data: IndexMap<_, _> = required.collect();

    let dispatcher = checker.clone();
    let context: Arc<dyn EngineExecutionContext> = Arc::new(context);
    let request = parameters.request.clone();
    Ok(parameters.scope().start(async move {
        let result = dispatcher.execute(&arguments, &object_data, &context, checker_type).await;
        if !matches!(result, Ok(CheckerResult::Success)) {
            request.note_failure();
        }
        result.map(SlotValue::Checker)
    }))
}

/// The selections that a check requires. Their own checks are skipped.
struct CheckerData {
    /// Where the variables of the required selections are resolved from.
    source: VariableSource,
    /// `None` if the checker declared this entry without selections: the data is then empty.
    required: Option<Arc<RequiredSelectionSet>>,
}
impl EngineObjectDataFactory for CheckerData {
    fn create(&self) -> BoxFuture<'_, Result<Arc<dyn SyncEngineObjectData>, Throwable>> {
        async move {
            let (source, required) = (&self.source, self.required.as_ref());
            let selections = match required {
                Some(required) => Some(source.selections(required).await?),
                None => None,
            };
            let result = match required {
                Some(required) => source.result_for(&required.selections().type_name),
                None => &source.current_result,
            };
            let reader = Reader { error_message: "missing from checker RSS", skip_access_check: true };
            Ok(Arc::new(reader.read(result, selections.as_ref()).await?) as Arc<dyn SyncEngineObjectData>)
        }
        .boxed()
    }
}
