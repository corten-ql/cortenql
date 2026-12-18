//! Steps that resolving and completing fields have in common.
use std::sync::Arc;

use futures_util::future::{BoxFuture, FutureExt};
use viaduct_errors::throwable::{IllegalStateException, Throwable};
use viaduct_graphql::parsed_selections::ParsedSelections;
use viaduct_graphql::values_resolver::coerce_variable_values;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::{GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::required_selection_set::{RequiredSelectionSet, RequiredSelectionSetId};
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::variables_resolver::ResolveContext;
use crate::api::viaduct_resolver_instrumentation::ResolverInstrumentationContext;
use crate::api::JsonMap;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::collect_fields::{
    CollectContext, CollectFields, CollectSubfields, Collected, CollectedField,
};
use crate::runtime::execution::context::EngineExecutionContextImpl;
use crate::runtime::execution::field_resolution_result::FetchedValue;
use crate::runtime::execution::legacy_input_interceptor::legacy_input_interceptor;
use crate::runtime::execution::object_engine_result::{Key, ObjectEngineResult};
use crate::runtime::execution::parameters::{ExecutionOrigin, ExecutionParameters};
use crate::runtime::mat::{MatSource, PlanContext};
use crate::runtime::object_data::lazy::as_node;
use crate::runtime::object_data::sync::Reader;
use crate::runtime::query_plan::{QueryPlan, SelectionSet};
use crate::runtime::resolvers::data_fetcher::as_fetcher_result;
use crate::runtime::select::{is_composite, ExecutionSelectionSet};

/// The fields to execute on the current object.
pub fn collect_fields(object_type: &GraphQLObjectType, parameters: &ExecutionParameters) -> Outcome<Arc<Collected>> {
    let context = collect_context(parameters);
    if let (true, ExecutionOrigin::ObjectTraversal(_), Some(field)) =
        (context.incremental_execution_enabled, &parameters.origin, &parameters.field)
    {
        // Each occurrence of the field can be in another `@defer`.
        return parameters.constants.collect_subfields.collect(&context, &object_type.name, field);
    }
    parameters.constants.collect_fields.collect(&context, &parameters.selection_set, &object_type.name, None)
}

/// For the plan of the parameters.
pub(crate) fn collect_context(parameters: &ExecutionParameters) -> CollectContext {
    CollectContext {
        schema: parameters.schema().clone(),
        variables: parameters.coerced_variables.clone(),
        fragments: parameters.query_plan.fragments.clone(),
        field_rss_origin_filtering_kill_switch_enabled: parameters
            .request
            .field_rss_origin_filtering_kill_switch_enabled,
        incremental_execution_enabled: parameters.request.incremental_execution_enabled,
    }
}

/// Whether the engine already has the value of the field, and nothing can fail or deny it.
pub(crate) fn is_engine_managed_field(parameters: &ExecutionParameters, field: &CollectedField) -> bool {
    field.field_name() == "__typename" || (field.field_name() == "id" && knows_node_id(parameters))
}
fn knows_node_id(parameters: &ExecutionParameters) -> bool {
    let object = &parameters.current_object_engine_result;
    let object_type = object.object_type();
    if !object_type.implements_interfaces.contains("Node") {
        return false;
    }
    let is_from_ledger = || match object.mat_source().map(|source| &**source) {
        Some(MatSource::Ledger(source)) => source.root_node_id.is_some(),
        _ => false,
    };
    let registry = &parameters.request.dispatcher_registry;
    (as_node(&parameters.source).is_some() || is_from_ledger())
        && registry.field_resolver(&object_type.name, "id").is_none()
        && registry.field_checker(&object_type.name, "id").is_none()
}

/// The key of the result of a field.
pub fn result_key(parameters: &ExecutionParameters, field: &CollectedField) -> Outcome<Key> {
    Ok(Key::new(field.field_name().clone(), field.alias().cloned(), parameters.step_info.arguments()?))
}

pub fn to_fetched_value(parameters: &ExecutionParameters, value: EngineValue) -> FetchedValue {
    match as_fetcher_result(&value) {
        Some(result) => FetchedValue {
            value: result.data.clone(),
            errors: result.errors.clone(),
            local_context: result.local_context.clone().unwrap_or_else(|| parameters.local_context.clone()),
            extensions: result.extensions.clone(),
        },
        None => FetchedValue { value, local_context: parameters.local_context.clone(), ..FetchedValue::default() },
    }
}

/// A resolver can wrap a value to say how the fields below it are resolved.
pub fn unwrap_resolution_value(value: &EngineValue, inherited: ResolutionPolicy) -> (&EngineValue, ResolutionPolicy) {
    match value {
        EngineValue::ParentManaged(wrapper) => (wrapper.value(), ResolutionPolicy::ParentManaged),
        EngineValue::StandardResolution(wrapper) => (wrapper.value(), ResolutionPolicy::Standard),
        EngineValue::ParentSupplied(wrapper) => (wrapper.value(), ResolutionPolicy::Standard),
        value => (value, inherited),
    }
}

/// What is selected on the current field, or `None` if its type has no fields.
pub fn engine_selection_set(
    parameters: &ExecutionParameters,
    context: &EngineExecutionContextImpl,
) -> Outcome<Option<Arc<dyn EngineSelectionSet>>> {
    let type_name = parameters.step_info.ty.inner_named_type();
    if !parameters.schema().schema().types.get(type_name).is_some_and(is_composite) {
        return Ok(None);
    }
    if parameters.request.mat.is_enabled {
        // The selections must know the plan, to find out which of them the resolver owns.
        let type_name = parameters.step_info.field_definition()?.ty.inner_named_type();
        let selections = parameters.field()?.selection_set()?.cloned();
        let selections = selections.unwrap_or_else(|| Arc::new(SelectionSet::new(type_name.clone(), Vec::new())));
        let plan = Some(parameters.query_plan.clone());
        let selections = ExecutionSelectionSet::create(&PlanContext::new(parameters), type_name, selections, plan)?;
        return Ok(Some(Arc::new(selections)));
    }
    let occurrences = parameters.field()?.occurrences().iter();
    let selections = occurrences.flat_map(|occurrence| occurrence.field.field.selection_set.iter().cloned());
    let scope = context.field_scope();
    let selections = ParsedSelections {
        type_name: type_name.to_string(),
        selections: selections.collect(),
        fragments: (*scope.fragments).clone(),
    };
    let variables = if scope.variables.is_empty() { &parameters.coerced_variables } else { &scope.variables };
    context.engine_selection_set_factory().from_parsed(selections, (**variables).clone()).map(Some)
}

/// The plan of a required selection set. Fails if the plan of the operation does not have it.
pub fn find_required_plan(id: RequiredSelectionSetId, parameters: &ExecutionParameters) -> Outcome<Arc<QueryPlan>> {
    let plan = parameters.query_plan_index.get(&id).cloned();
    plan.ok_or_else(|| {
        IllegalStateException(format!("Missing QueryPlan for RequiredSelectionSet {id:?}")).into()
    })
}

/// What the variables of a plan are computed from.
#[derive(Clone)]
pub struct VariableSource {
    pub context: EngineExecutionContextImpl,
    pub arguments: Arc<JsonMap>,
    pub current_result: ObjectEngineResult,
    pub query_result: ObjectEngineResult,
    pub instrumentation: Option<ResolverInstrumentationContext>,
}
impl VariableSource {
    /// Runs the variables resolvers of the plan. They can require selections that have variables too.
    pub fn resolve<'a>(&'a self, plan: &'a QueryPlan) -> BoxFuture<'a, Outcome<Arc<JsonMap>>> {
        async move {
            let mut raw = JsonMap::new();
            for resolver in &plan.variables_resolvers {
                let object_data = self.object_data(resolver.required_selection_set()).await?;
                let resolve_context = ResolveContext { object_data, arguments: self.arguments.clone() };
                let context: Arc<dyn EngineExecutionContext> = Arc::new(self.context.clone());
                raw.extend(resolver.resolve(&resolve_context, &context).await?);
            }
            let schema = self.context.full_schema().schema();
            coerce_variable_values(schema, &plan.variable_definitions, &raw, Some(legacy_input_interceptor))
                .map(Arc::new)
        }
        .boxed()
    }

    async fn object_data(
        &self,
        required: Option<&Arc<RequiredSelectionSet>>,
    ) -> Outcome<Arc<dyn SyncEngineObjectData>> {
        let (selections, result) = match required {
            None => (None, &self.current_result),
            Some(required) => {
                (Some(self.selections(required).await?), self.result_for(&required.selections().type_name))
            }
        };
        let reader = Reader {
            error_message: "missing from variable RSS",
            skip_access_check: required.is_some_and(|required| required.for_checker()),
            instrumentation: self.instrumentation.as_ref(),
        };
        Ok(Arc::new(reader.read(result, selections.as_ref(), None).await?))
    }

    /// The selections with the values of their variables.
    pub async fn selections(&self, required: &RequiredSelectionSet) -> Outcome<Arc<dyn EngineSelectionSet>> {
        let plan = find_required_plan(required.id(), self.context.require_execution()?)?;
        let variables = self.resolve(&plan).await?;
        let factory = self.context.engine_selection_set_factory();
        factory.from_parsed(required.selections().clone(), (*variables).clone())
    }

    /// The query result for selections on the query type, otherwise the current object.
    pub fn result_for(&self, type_name: &str) -> &ObjectEngineResult {
        let query = self.context.full_schema().schema().schema_definition.query.as_ref();
        match query.is_some_and(|query| query.name == type_name) {
            true => &self.query_result,
            false => &self.current_result,
        }
    }
}

pub(crate) fn illegal_state(message: impl Into<String>) -> Throwable {
    IllegalStateException(message.into()).into()
}
