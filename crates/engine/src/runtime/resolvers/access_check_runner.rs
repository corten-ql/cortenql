//! Runs the access checks of fields and types.
use std::sync::Arc;

use apollo_compiler::ast::Type;
use apollo_compiler::collections::IndexMap;
use apollo_compiler::schema::ExtendedType;
use futures_util::future::{BoxFuture, FutureExt};
use viaduct_errors::throwable::Throwable;

use crate::api::checker_executor::CheckerType;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::viaduct_resolver_instrumentation::ResolverInstrumentationContext;
use crate::api::JsonMap;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::field_helpers::{illegal_state, VariableSource};
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldResolutionResult};
use crate::runtime::execution::field_resolver::launch_query_plan;
use crate::runtime::execution::object_engine_result::{ObjectEngineResult, SlotValue};
use crate::runtime::execution::parameters::{ChildQueryPlanTarget, ExecutionParameters};
use crate::runtime::instrumentation::{AccessCheck, AccessCheckParameters};
use crate::runtime::object_data::sync::Reader;
use crate::runtime::query_plan::flatten_index;
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;
use crate::runtime::resolvers::dispatcher::{CheckerDispatcher, EngineObjectDataFactory};
use crate::runtime::value::Value;

/// The result of a check, or null if there is nothing to check.
pub type CheckValue = Value<SlotValue>;

fn is_unchecked(check: &CheckValue) -> bool {
    matches!(check, Value::Sync(SlotValue::Null))
}

/// Runs the check of the current field.
pub fn field_check(
    parameters: &Arc<ExecutionParameters>,
    environment: &Arc<DataFetchingEnvironment>,
) -> Outcome<CheckValue> {
    let (type_name, field_name) = (&parameters.step_info.object_type()?.name, environment.field.field_name());
    let Some(checker) = parameters.request.dispatcher_registry.field_checker(type_name, field_name) else {
        return Ok(Value::Sync(SlotValue::Null));
    };
    let result = &parameters.current_object_engine_result;
    let arguments = environment.shared_arguments().clone();
    execute(parameters, environment, checker, result, arguments, CheckerType::Field)
}

/// Runs the check of the type of an object that the current field, or an item of it, resolved to.
pub fn type_check(
    parameters: &Arc<ExecutionParameters>,
    environment: &Arc<DataFetchingEnvironment>,
    object: &ObjectEngineResult,
    field_result: &FieldResolutionResult,
) -> Outcome<CheckValue> {
    let object_type = object.object_type();
    let Some(checker) = parameters.request.dispatcher_registry.type_checker(&object_type.name) else {
        return Ok(Value::Sync(SlotValue::Null));
    };
    let plans = environment.field.field().field_type_child_plans.plans_for(&object_type.name)?;
    let mut parameters = parameters.clone();
    if !plans.is_empty() {
        let query_plan_index = parameters.query_plan_index.merge(&flatten_index(plans.iter()));
        parameters = Arc::new(ExecutionParameters { query_plan_index, ..ExecutionParameters::clone(&parameters) });
    }
    for plan in plans.iter() {
        let target = ChildQueryPlanTarget::ResolvedFieldObjectResult {
            object_result: object.clone(),
            source: field_result.original_source.clone(),
        };
        launch_query_plan(&parameters, plan, Some(&**environment), target, &[])?;
    }
    execute(&parameters, environment, checker, object, Arc::default(), CheckerType::Type)
}

/// Adds the check of the type that the field resolves to. Items of lists are checked on their own.
pub fn combine_with_type_check(
    parameters: &Arc<ExecutionParameters>,
    environment: &Arc<DataFetchingEnvironment>,
    field_check: CheckValue,
    field_type: &Type,
    field_result: Value<Arc<FieldResolutionResult>>,
) -> Outcome<CheckValue> {
    let Type::Named(type_name) = field_type else { return Ok(field_check) };
    let can_have_check = match parameters.schema().schema().types.get(type_name) {
        Some(ExtendedType::Object(_)) => parameters.request.dispatcher_registry.type_checker(type_name).is_some(),
        Some(ExtendedType::Interface(_) | ExtendedType::Union(_)) => true,
        _ => false,
    };
    if !can_have_check {
        return Ok(field_check);
    }
    let (parameters, environment) = (parameters.clone(), environment.clone());
    field_result.flat_map(move |result| {
        let object = match &result.engine_result {
            EngineResult::Object(object) => object,
            EngineResult::Null => return Ok(field_check),
            other => {
                let message = format!("Expected engineResult to be instance of ObjectEngineResultImpl, got {other:?}");
                return Err(illegal_state(message));
            }
        };
        let type_check = type_check(&parameters, &environment, object, &result)?;
        if is_unchecked(&type_check) {
            return Ok(field_check);
        }
        if is_unchecked(&field_check) {
            return Ok(type_check);
        }
        field_check.flat_map(|field_result| {
            type_check.map(move |type_result| match (type_result, field_result) {
                (SlotValue::Checker(type_result), SlotValue::Checker(field_result)) => {
                    Ok(SlotValue::Checker(type_result.combine(&field_result)))
                }
                _ => Err(illegal_state("Expected non-null field and type checker results")),
            })
        })
    })
}

fn execute(
    parameters: &Arc<ExecutionParameters>,
    environment: &Arc<DataFetchingEnvironment>,
    checker: &Arc<dyn CheckerDispatcher>,
    object: &ObjectEngineResult,
    arguments: Arc<JsonMap>,
    checker_type: CheckerType,
) -> Outcome<CheckValue> {
    let mut context = parameters.engine_execution_context();
    context.field_path = Some(environment.parameters.path().clone());
    let source = VariableSource {
        context: context.clone(),
        arguments: arguments.clone(),
        current_result: object.clone(),
        query_result: parameters.query_engine_result.clone(),
        instrumentation: None,
    };
    let required = checker.required_selection_sets().iter().map(|(key, required)| {
        let (source, required, environment) = (source.clone(), required.clone(), environment.clone());
        let data: Arc<dyn EngineObjectDataFactory> = Arc::new(CheckerData { source, required, environment });
        (key.clone(), data)
    });
    let object_data: IndexMap<_, _> = required.collect();

    let dispatcher = checker.clone();
    let context: Arc<dyn EngineExecutionContext> = Arc::new(context);
    let check: AccessCheck = Box::new(move || {
        async move { dispatcher.execute(&arguments, &object_data, &context, checker_type).await }.boxed()
    });
    let metadata = checker.checker_metadata().cloned();
    let check_parameters = AccessCheckParameters { environment: environment.clone(), checker_type, metadata };
    let check = parameters.constants.instrumentation.instrument_access_check(check, &check_parameters)?;
    let result = parameters.scope().start_deferred(async move { check().await.map(SlotValue::Checker) });
    Ok(Value::from_deferred(result))
}

/// The selections that a check requires. Their own checks are skipped.
struct CheckerData {
    source: VariableSource,
    required: Option<Arc<RequiredSelectionSet>>,
    environment: Arc<DataFetchingEnvironment>,
}
impl EngineObjectDataFactory for CheckerData {
    fn create<'a>(
        &'a self,
        instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<Arc<dyn SyncEngineObjectData>, Throwable>> {
        async move {
            let source = VariableSource { instrumentation: instrumentation.cloned(), ..self.source.clone() };
            let required = self.required.as_ref();
            let selections = match required {
                Some(required) if required.execution_condition().should_execute(Some(&*self.environment)) => {
                    Some(source.selections(required).await?)
                }
                _ => None,
            };
            let result = match required {
                Some(required) => source.result_for(&required.selections().type_name),
                None => &source.current_result,
            };
            let reader =
                Reader { error_message: "missing from checker RSS", skip_access_check: true, instrumentation };
            Ok(Arc::new(reader.read(result, selections.as_ref(), None).await?) as Arc<dyn SyncEngineObjectData>)
        }
        .boxed()
    }
}
