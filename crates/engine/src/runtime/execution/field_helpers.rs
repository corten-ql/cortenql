//! Steps that fetching (`field_resolver`) and completing (`field_completer`) fields have in common: which
//! fields an object has, the key of a field's result, and what a fetched value means. Also `VariableSource`,
//! which computes the variables of child plans.
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use cortenql_errors::exceptions::InternalError;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use cortenql_graphql::values_resolver::coerce_variable_values;
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::Value as JsonValue;
use tokio::sync::OnceCell;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::{GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::required_selection_set::{RequiredSelectionSet, RequiredSelectionSetId};
use crate::api::variables_resolver::{ResolveContext, VariablesResolver};
use crate::api::JsonMap;
use crate::runtime::argument_size::json_bytes;
use crate::runtime::execution::collect_fields::{CollectContext, Collected, CollectedField, KnownFields};
use crate::runtime::execution::context::EngineExecutionContextImpl;
use crate::runtime::execution::field_resolution_result::FetchedValue;
use crate::runtime::execution::needed_fields::Told;
use crate::runtime::execution::object_engine_result::{Key, ObjectEngineResult};
use crate::runtime::execution::parameters::{ExecutionOrigin, ExecutionParameters};
use crate::runtime::execution::step_info::SharedVariables;
use crate::runtime::object_data::lazy::as_node;
use crate::runtime::object_data::sync::Reader;
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::resolvers::data_fetcher::{as_fetcher_result, DataFetcherResult};
use crate::runtime::select::is_composite;
use crate::runtime::value::Outcome;

/// The fields to execute on the current object, which is of type `object_type`.
///
/// If parts can be delivered later, an object below a field collects the selections of each occurrence of that
/// field on its own. Otherwise the merged selection set of the parameters is collected. Results are cached
/// per execution, and with the plan if they are the same for each request.
pub fn collect_fields(object_type: &GraphQLObjectType, parameters: &ExecutionParameters) -> Outcome<Arc<Collected>> {
    let collect = || collect_for_request(object_type, parameters);
    match known_fields(parameters) {
        Some(known) => known.get_or_collect(&object_type.name, collect),
        None => collect(),
    }
}

/// Where the plan remembers the fields of the current object for the next requests. `None` if they can differ between
/// requests.
fn known_fields(parameters: &ExecutionParameters) -> Option<&KnownFields> {
    let plan = &parameters.plan.query_plan;
    if parameters.constants.can_deliver_in_parts || !plan.has_fixed_fields() {
        return None;
    }
    let (selections, known) = match (&parameters.origin, &parameters.field) {
        (ExecutionOrigin::ObjectTraversal(_), Some(field)) => (field.selection_set().ok()??, &field.subfields),
        _ => (&plan.selection_set, &*plan.root_fields),
    };
    Arc::ptr_eq(selections, &parameters.selection_set).then_some(known)
}

/// The fields of the current object, from the cache of the request or collected now.
fn collect_for_request(object_type: &GraphQLObjectType, parameters: &ExecutionParameters) -> Outcome<Arc<Collected>> {
    let context = collect_context(parameters);
    if let (true, ExecutionOrigin::ObjectTraversal(_), Some(field)) =
        (context.incremental_execution_enabled, &parameters.origin, &parameters.field)
    {
        // Each occurrence of the field can be in another `@defer`.
        return parameters.constants.collect_subfields.collect(&context, &object_type.name, field);
    }
    parameters.constants.collect_fields.collect(&context, &parameters.selection_set, &object_type.name, None)
}

/// The context for collecting fields of the plan of the parameters.
pub(crate) fn collect_context(parameters: &ExecutionParameters) -> CollectContext {
    CollectContext {
        schema: parameters.schema().clone(),
        variables: parameters.plan.coerced_variables.clone(),
        fragments: parameters.plan.query_plan.fragments.clone(),
        incremental_execution_enabled: parameters.constants.can_deliver_in_parts,
    }
}

/// Whether the engine already has the value of the field, and nothing can fail or deny it: `__typename`,
/// or the `id` of a node whose ID the engine knows.
pub(crate) fn is_engine_managed_field(parameters: &ExecutionParameters, field: &CollectedField) -> bool {
    field.field_name() == "__typename" || (field.field_name() == "id" && knows_node_id(parameters))
}
/// Whether the current object is a `Node` that came from a node reference, and its `id` field has neither a resolver nor a checker.
fn knows_node_id(parameters: &ExecutionParameters) -> bool {
    let object = &parameters.current_object_engine_result;
    let object_type = object.object_type();
    if !object_type.implements_interfaces.contains("Node") {
        return false;
    }
    let registry = &parameters.request.dispatcher_registry;
    as_node(&parameters.source).is_some()
        && registry.field_resolver(&object_type.name, "id").is_none()
        && registry.field_checker(&object_type.name, "id").is_none()
}

/// Whether the schema has an object type with this name that implements `Node`.
pub fn is_node_type(schema: &EngineSchema, type_name: &str) -> bool {
    let object_type = schema.schema().get_object(type_name);
    object_type.is_some_and(|it| it.implements_interfaces.iter().any(|interface| interface.name == "Node"))
}

/// The key of the result of a field in its object: name, alias and coerced arguments. The parameters
/// are those of the field. Fails if the arguments cannot be coerced.
pub fn result_key(parameters: &ExecutionParameters, field: &CollectedField) -> Outcome<Key> {
    let arguments = parameters.step_info.arguments()?;
    let is_hidden = asks_for_hidden_node(parameters, field, &arguments);
    let key = Key::new(field.field_name().clone(), field.alias().cloned(), arguments);
    Ok(if is_hidden { key.hidden() } else { key })
}
/// Whether this is `node` or `nodes` of the query type, and the client asks for an object of a type that it does not see
/// as a node.
/// The built-in resolver refuses that to the client, but not to a resolver.
fn asks_for_hidden_node(parameters: &ExecutionParameters, field: &CollectedField, arguments: &JsonMap) -> bool {
    let argument = match field.field_name().as_str() {
        "node" => "id",
        "nodes" => "ids",
        _ => return false,
    };
    let request = &parameters.request;
    if !parameters.plan.is_from_client || request.scoped_schema == *request.full_schema {
        return false;
    }
    let query = request.full_schema.schema().schema_definition.query.as_ref();
    let is_hidden = |id: &JsonValue| {
        let id = id.as_str().and_then(|id| request.global_id_codec.deserialize(id).ok());
        id.is_some_and(|id| !is_node_type(&request.scoped_schema, &id.type_name))
    };
    query.is_some_and(|query| query.name == parameters.current_object_engine_result.object_type().name)
        && arguments.get(argument).is_some_and(|ids| match ids {
            JsonValue::Array(ids) => ids.iter().any(is_hidden),
            id => is_hidden(id),
        })
}

/// Like [`result_key`], but also gives a field with invalid arguments a key, for the cell that has the failure. The
/// failure is part of the key, under a name that no argument can have.
pub fn result_or_failure_key(parameters: &ExecutionParameters, field: &CollectedField) -> Key {
    result_key(parameters, field).unwrap_or_else(|failure| {
        let arguments = JsonMap::from_iter([("".into(), failure.to_string().into())]);
        Key::new(field.field_name().clone(), field.alias().cloned(), arguments)
    })
}

/// Unpacks what a data fetcher returned. A `DataFetcherResult` gives its data and errors. Any other value is the
/// data itself.
pub fn to_fetched_value(value: EngineValue) -> FetchedValue {
    match as_fetcher_result(&value) {
        Some(DataFetcherResult { data, errors, missing }) => {
            FetchedValue { value: data.clone(), errors: errors.clone(), missing: missing.clone() }
        }
        None => FetchedValue { value, ..FetchedValue::default() },
    }
}

/// What is selected on the current field, as its resolver sees it, or `None` if its type has no fields.
///
/// They are made from the selections of all occurrences of the field, with the fragments
/// and variables of the scope of `context`. A selective resolver is also told what others need of its object.
/// `is_reference_to_root_field` says that the field gave such a reference, and that these are for the root field.
/// Whether that one is selective only shows when it is resolved, so it is always told everything.
pub fn engine_selection_set(
    parameters: &ExecutionParameters,
    context: &EngineExecutionContextImpl,
    is_reference_to_root_field: bool,
) -> Outcome<Option<Arc<dyn EngineSelectionSet>>> {
    let type_name = parameters.step_info.ty.inner_named_type();
    if !parameters.schema().schema().types.get(type_name).is_some_and(is_composite) {
        return Ok(None);
    }
    let (field, scope) = (parameters.field()?, context.field_scope());
    let variables = if scope.variables.is_empty() { &parameters.plan.coerced_variables } else { &scope.variables };
    let needs_all = is_reference_to_root_field || is_resolved_selectively(parameters)?;
    let told = if needs_all { Told::new(parameters)? } else { None };
    let known = told.as_ref().map_or(&*parameters.constants.resolver_selections, Told::known);
    if let Some(selections) = known.get(field, &scope.fragments, variables) {
        return Ok(Some(selections));
    }
    let needed = match &told {
        Some(told) => told.selections(parameters, type_name)?,
        None => None,
    };
    let (selections, fragments, values) = match needed {
        Some(selections) => (selections, FragmentDefinitions::default(), JsonMap::new()),
        None => {
            let own = field.occurrences().iter().flat_map(|occurrence| &occurrence.field.field.selection_set);
            (own.cloned().collect(), (*scope.fragments).clone(), (**variables).clone())
        }
    };
    let selections = ParsedSelections { type_name: type_name.to_string(), selections, fragments };
    let selections = context.engine_selection_set_factory().from_parsed(selections, values)?;
    known.insert(field, &scope.fragments, variables, &selections);
    Ok(Some(selections))
}

/// Whether the field has a selective resolver, or can lead to a node that has one.
fn is_resolved_selectively(parameters: &ExecutionParameters) -> Outcome<bool> {
    let (object_type, field) = (&parameters.step_info.object_type()?.name, parameters.field()?.field_name());
    is_selective(&parameters.request, object_type, field, parameters.step_info.ty.inner_named_type())
}
/// The same for a field of an object type, whose value has the type `value_type`.
pub(crate) fn is_selective(
    request: &super::context::RequestState,
    object_type: &str,
    field: &str,
    value_type: &str,
) -> Outcome<bool> {
    let registry = &request.dispatcher_registry;
    if registry.field_resolver(object_type, field).is_some_and(|resolver| resolver.is_selective()) {
        return Ok(true);
    }
    let types = request.full_schema.rels().possible_object_types(value_type)?;
    let is_selective = |name| registry.node_resolver(name).is_some_and(|resolver| resolver.is_selective());
    Ok(types.iter().any(|name| is_selective(name)))
}

/// The selections that resolvers got in this operation, so that all nodes of a list share theirs. By the address of
/// the field. Only the last ones of each field are kept, because a child plan can have new variables for every object.
#[derive(Default)]
pub struct ResolverSelections(Mutex<HashMap<usize, FieldSelections>>);
/// The selections on a field, with what they were made from. Keeping that also keeps its addresses from being used
/// for something else.
struct FieldSelections {
    field: Arc<CollectedField>,
    fragments: Arc<FragmentDefinitions>,
    variables: Arc<JsonMap>,
    selections: Arc<dyn EngineSelectionSet>,
}
impl ResolverSelections {
    fn get(
        &self,
        field: &Arc<CollectedField>,
        fragments: &Arc<FragmentDefinitions>,
        variables: &Arc<JsonMap>,
    ) -> Option<Arc<dyn EngineSelectionSet>> {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let known = all.get(&(Arc::as_ptr(field) as usize))?;
        let is_same = Arc::ptr_eq(&known.fragments, fragments) && Arc::ptr_eq(&known.variables, variables);
        is_same.then(|| known.selections.clone())
    }
    fn insert(
        &self,
        field: &Arc<CollectedField>,
        fragments: &Arc<FragmentDefinitions>,
        variables: &Arc<JsonMap>,
        selections: &Arc<dyn EngineSelectionSet>,
    ) {
        let known = FieldSelections {
            field: field.clone(),
            fragments: fragments.clone(),
            variables: variables.clone(),
            selections: selections.clone(),
        };
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert(Arc::as_ptr(&known.field) as usize, known);
    }
}

/// The plan of a required selection set, from the index of the operation's plan. Fails if the index does
/// not have it.
pub fn find_required_plan(id: RequiredSelectionSetId, parameters: &ExecutionParameters) -> Outcome<Arc<QueryPlan>> {
    let plan = parameters.plan.query_plan_index.get(&id).cloned();
    plan.ok_or_else(|| internal_error(format!("Missing QueryPlan for RequiredSelectionSet {id:?}")))
}

/// What the variables resolvers of one field, or of the check of one object, gave.
///
/// The variables of a required selection set are needed to fetch it and again to read it. Each resolver runs once,
/// because one that gives something else the second time, or fails, would make the reader wait for fields that nobody
/// fetches.
#[derive(Default)]
pub struct ResolvedVariables(Mutex<HashMap<usize, Arc<OnceCell<Outcome<JsonMap>>>>>);
impl ResolvedVariables {
    /// Where the variables of this resolver are kept. By its address, which stays the same as long as the engine.
    fn of(&self, resolver: &Arc<dyn VariablesResolver>) -> Arc<OnceCell<Outcome<JsonMap>>> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.entry(Arc::as_ptr(resolver).cast::<()>() as usize).or_default().clone()
    }
}

/// What the variables of a child plan are computed from.
#[derive(Clone)]
pub struct VariableSource {
    /// The context that the variables resolvers run with.
    pub context: EngineExecutionContextImpl,
    /// The arguments of the field that the plan belongs to.
    pub arguments: Arc<JsonMap>,
    /// The object that the field is on.
    pub current_result: ObjectEngineResult,
    /// The result of the query type, for selections on it.
    pub query_result: ObjectEngineResult,
    /// What was resolved before, for all required selections of the field or the check.
    pub resolved: Arc<ResolvedVariables>,
}
impl VariableSource {
    /// Runs the variables resolvers of the plan one after the other, unless they ran before, and coerces what they
    /// give to the variable definitions of the plan. They can require selections that have variables too.
    ///
    /// Fails if a resolver fails, if its required selections cannot be read, or if a value does not fit.
    pub fn resolve<'a>(&'a self, plan: &'a QueryPlan) -> BoxFuture<'a, Outcome<Arc<JsonMap>>> {
        async move {
            if let Some(shared) = self.shared(plan)? {
                return shared.variables.clone();
            }
            let mut raw = JsonMap::new();
            for resolver in &plan.variables_resolvers {
                let resolved = self.resolved.of(resolver);
                raw.extend(resolved.get_or_init(|| self.run(resolver)).await.clone()?);
            }
            let schema = self.context.full_schema().schema();
            coerce_variable_values(schema, &plan.variable_definitions, &raw).map(Arc::new)
        }
        .boxed()
    }

    /// The variables of the plan, if the arguments of the field are enough to know them. The objects of a list have
    /// the same ones then.
    fn shared(&self, plan: &QueryPlan) -> Outcome<Option<Arc<SharedVariables>>> {
        if plan.variables_resolvers.is_empty() || self.arguments.is_empty() {
            return Ok(None);
        }
        let compute = || {
            let known = plan.variables_resolvers.iter().map(|resolver| resolver.known_values(&self.arguments));
            let raw = known.collect::<Option<Vec<_>>>()?.into_iter().flatten().collect();
            let schema = self.context.full_schema().schema();
            Some(coerce_variable_values(schema, &plan.variable_definitions, &raw))
        };
        Ok(self.context.require_execution()?.plan.arguments.variables_of(plan, &self.arguments, compute))
    }

    /// Counts variables that come from arguments, but that the objects of a list do not share, because others of the
    /// plan come from the object. Fails if they take more memory than all arguments of the operation can.
    fn count_copy(&self, copied: &JsonMap) -> Outcome<()> {
        let request = &self.context.request;
        let (bytes, maximum) = (json_bytes(copied), request.max_argument_bytes);
        if request.caches.copied_argument_bytes.fetch_add(bytes, Ordering::Relaxed).saturating_add(bytes) <= maximum {
            return Ok(());
        }
        Err(illegal_state(format!(
            "The variables of required selections copy more than {maximum} bytes of arguments, because others of them \
             come from a field and each object gets its own"
        )))
    }

    /// Runs one variables resolver.
    async fn run(&self, resolver: &Arc<dyn VariablesResolver>) -> Outcome<JsonMap> {
        if let Some(known) = resolver.known_values(&self.arguments) {
            return self.count_copy(&known).map(|()| known);
        }
        let object_data = self.object_data(resolver.required_selection_set()).await?;
        let resolve_context = ResolveContext { object_data, arguments: self.arguments.clone() };
        let context: Arc<dyn EngineExecutionContext> = Arc::new(self.context.clone());
        resolver.resolve(&resolve_context, &context).await
    }

    /// The data that a variables resolver reads: its required selections with their values, read from the
    /// query result or the current object. Without required selections, an empty object of the current type.
    /// Selections for a checker are read without access checks.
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
        let is_for_checker = required.is_some_and(|required| required.for_checker());
        let reader = Reader { error_message: "missing from variable RSS", skip_access_check: is_for_checker };
        Ok(Arc::new(reader.read(result, selections.as_ref()).await?))
    }

    /// The selections with the values of their variables, which are resolved first. Fails before execution
    /// starts, or if the operation has no plan for them.
    pub async fn selections(&self, required: &RequiredSelectionSet) -> Outcome<Arc<dyn EngineSelectionSet>> {
        let plan = find_required_plan(required.id(), self.context.require_execution()?)?;
        let factory = self.context.engine_selection_set_factory();
        let with = |variables: &JsonMap| factory.from_parsed(required.selections().clone(), variables.clone());
        if let Some(shared) = self.shared(&plan)? {
            return shared.selections.get_or_init(|| with(&*shared.variables.clone()?)).clone();
        }
        with(&*self.resolve(&plan).await?)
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

/// An [`InternalError`], for what cannot happen if the engine is right. Logs `detail`, and the client does not see it.
#[track_caller]
pub(crate) fn internal_error(detail: impl Into<String>) -> Throwable {
    InternalError::new(detail).into()
}

/// An `IllegalStateException` with this message, for what a module did wrong, or a request that is too large.
pub(crate) fn illegal_state(message: impl Into<String>) -> Throwable {
    IllegalStateException(message.into()).into()
}

/// How many levels of nested objects are executed on one stack.
const LEVELS_PER_STACK: usize = 16;

/// Whether the object that the current field resolved to should be fetched, and completed, in a task of its own.
///
/// Both go down from an object to the ones in it, and a client can nest them up to `MAX_LEVELS`. On one
/// stack that would overflow it, which ends the process.
pub fn needs_new_stack(parameters: &ExecutionParameters) -> bool {
    parameters.path().level().is_multiple_of(LEVELS_PER_STACK)
}
