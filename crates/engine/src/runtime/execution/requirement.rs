//! What a resolver or an access check requires, and the data that it gets for it.
//!
//! A [`Requirement`] is a required selection set for one field. If the arguments of the field are enough to know its
//! variables, its selections are a part of the plan of the object, see `demand`. If not, [`Requirement::ready`] runs
//! the resolvers of the variables first, and then adds the selections to the object.
//!
//! [`Reader`] waits for the selections and copies the values into an object that can be read without waiting.
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use apollo_compiler::ast::Selection;
use apollo_compiler::collections::IndexSet;
use apollo_compiler::Name;
use cortenql_errors::error::Error;
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::parsed_selections::ParsedSelections;
use cortenql_graphql::value_extensions::collect_variable_references;
use cortenql_graphql::values_resolver::coerce_variable_values;
use futures_util::future::{BoxFuture, FutureExt};
use tokio::sync::OnceCell;

use crate::api::caller::Caller;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::field_resolver_executor::SyncValueGetter;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::variables_resolver::{ResolveContext, VariablesResolver};
use crate::api::JsonMap;
use crate::runtime::argument_size::json_bytes;
use crate::runtime::execution::context::StandardExecutionContext;
use crate::runtime::execution::demand::{is_included, Asker, Demand, Origin, Part};
use crate::runtime::execution::object::Object;
use crate::runtime::execution::read::Reader;
use crate::runtime::execution::request::RequestState;
use crate::runtime::select::{create_selections, directives_of};
use crate::runtime::value::Outcome;

/// A required selection set whose variables have values.
pub struct Ready {
    /// The selections, as something to resolve.
    pub demand: Arc<Demand>,
    /// The same selections, as something to read.
    pub selections: Arc<dyn EngineSelectionSet>,
}

/// What a resolver or an access check requires, of the object of its field or of the query type.
#[derive(Clone)]
pub struct Requirement {
    required: Arc<RequiredSelectionSet>,
    /// The resolvers of the variables that the selections use. One that is only in a part that is always skipped is not
    /// used.
    variables: Vec<Arc<dyn VariablesResolver>>,
    caller: Option<Arc<Caller>>,
    /// Whether it is required of the query type.
    pub is_on_query: bool,
    /// `None` if a variable comes from a resolver that has to run first.
    pub known: Option<Outcome<Arc<Ready>>>,
}

impl Requirement {
    /// `arguments` are those of the field that requires this, if they are valid. `caller` is its resolver, if that is
    /// who requires it.
    pub fn new(
        request: &RequestState,
        required: &Arc<RequiredSelectionSet>,
        arguments: Option<&Arc<JsonMap>>,
        caller: Option<&Arc<Caller>>,
        is_on_query: bool,
    ) -> Self {
        let mut variables = required.variables_resolvers.clone();
        if !variables.is_empty() {
            let used = used_variables(&request.full_schema, &required.selections);
            variables.retain(|resolver| resolver.variable_names().iter().any(|name| used.contains(name.as_str())));
        }
        let mut new = Self { required: required.clone(), variables, caller: caller.cloned(), is_on_query, known: None };
        new.known = new.known_variables(request, arguments).map(|variables| new.with_variables(request, variables?));
        new
    }

    /// Finds this requirement again among others.
    pub fn address(&self) -> usize {
        Arc::as_ptr(&self.required).addr()
    }

    /// The variables, if the arguments of the field are enough to know them.
    fn known_variables(&self, request: &RequestState, arguments: Option<&Arc<JsonMap>>) -> Option<Outcome<JsonMap>> {
        let mut values = JsonMap::new();
        for resolver in &self.variables {
            values.extend(resolver.known_values(arguments?)?);
        }
        Some(self.coerce(request, &values))
    }
    fn coerce(&self, request: &RequestState, values: &JsonMap) -> Outcome<JsonMap> {
        let schema = request.full_schema.schema();
        let is_unused = |name: &str| {
            let mut resolvers = self.required.variables_resolvers.iter();
            let has_name =
                |resolver: &Arc<dyn VariablesResolver>| resolver.variable_names().iter().any(|it| it == name);
            let resolver = resolvers.find(|resolver| has_name(resolver));
            resolver.is_some() && !self.variables.iter().any(has_name)
        };
        let definitions = self.required.variable_definitions(schema)?.iter();
        coerce_variable_values(schema, definitions.filter(|definition| !is_unused(&definition.name)), values)
    }

    fn with_variables(&self, request: &RequestState, variables: JsonMap) -> Outcome<Arc<Ready>> {
        let selections = create_selections(&request.full_schema, self.required.selections.clone(), variables.clone())?;
        Ok(Arc::new(Ready { demand: Demand::new(vec![self.part(Some(Arc::new(variables)))]), selections }))
    }
    /// The selections for a resolver that has to be told what can be needed later.
    pub fn with_unknown_variables(&self) -> Part {
        self.part(None)
    }
    fn part(&self, variables: Option<Arc<JsonMap>>) -> Part {
        let origin = Origin {
            asker: if self.required.for_checker { Asker::Checker } else { Asker::Resolver },
            fragments: Arc::new(self.required.selections.fragments.clone()),
            variables,
            attribution: self.required.attribution.clone().unwrap_or_default(),
            caller: self.caller.clone(),
            defers: false,
        };
        Part::root(self.required.selections.selections.clone(), Arc::new(origin))
    }

    /// What the resolvers of the variables require themselves.
    pub fn for_variables(&self, request: &RequestState, arguments: Option<&Arc<JsonMap>>) -> Vec<Self> {
        let no_arguments = JsonMap::new();
        let is_unknown = |resolver: &&Arc<dyn VariablesResolver>| {
            resolver.known_values(arguments.map_or(&no_arguments, |arguments| arguments)).is_none()
        };
        let resolvers = self.variables.iter().filter(is_unknown);
        resolvers.filter_map(|resolver| self.of_variable(request, resolver, arguments)).collect()
    }
    fn of_variable(
        &self,
        request: &RequestState,
        resolver: &Arc<dyn VariablesResolver>,
        arguments: Option<&Arc<JsonMap>>,
    ) -> Option<Self> {
        let required = resolver.required_selection_set()?;
        let is_on_query = request.is_query_type(&required.selections.type_name);
        Some(Self::new(request, required, arguments, self.caller.as_ref(), is_on_query))
    }

    /// Resolves the variables and starts to resolve the selections. The plan of the object already has those on the object
    /// itself, if the variables were known.
    ///
    /// Fails if a variable cannot be resolved.
    pub fn ready<'a>(&'a self, place: &'a RequiringPlace) -> BoxFuture<'a, Outcome<Arc<Ready>>> {
        async move {
            if let Some(known) = &self.known {
                let known = known.clone()?;
                if self.is_on_query {
                    self.target(place)?.add(&known.demand)?;
                }
                return Ok(known);
            }
            let request = &place.context.request;
            let mut values = JsonMap::new();
            for resolver in &self.variables {
                let resolved = place.variables.of(resolver);
                values.extend(resolved.get_or_init(|| self.run(resolver, place)).await.clone()?);
            }
            let ready = self.with_variables(request, self.coerce(request, &values)?)?;
            self.target(place)?.add(&ready.demand)?;
            Ok(ready)
        }
        .boxed()
    }

    /// Runs the resolver of a variable, with the data that it requires.
    async fn run(&self, resolver: &Arc<dyn VariablesResolver>, place: &RequiringPlace) -> Outcome<JsonMap> {
        let request = &place.context.request;
        if let Some(known) = resolver.known_values(&place.arguments) {
            return count_copy(request, &known).map(|()| known);
        }
        let required = self.of_variable(request, resolver, Some(&place.arguments));
        let object_data = match required {
            Some(required) => required.read(place, "missing from variable RSS").await?,
            None => Reader::empty(place.object.object_type(), "missing from variable RSS"),
        };
        let resolve_context = ResolveContext { object_data, arguments: place.arguments.clone() };
        let context: Arc<dyn EngineExecutionContext> = Arc::new(place.context.clone());
        resolver.resolve(&resolve_context, &context).await
    }

    /// The object that the selections are on.
    fn target(&self, place: &RequiringPlace) -> Outcome<Object> {
        match self.is_on_query {
            true => place.context.require_place()?.operation.query(),
            false => Ok(place.object.clone()),
        }
    }

    /// Waits for the selections. `error_message` tells the author of the module how to fix the read of a field that is
    /// not among them.
    pub async fn read(&self, place: &RequiringPlace, error_message: &str) -> Outcome<Arc<dyn SyncEngineObjectData>> {
        let ready = self.ready(place).await?;
        let reader = Reader { error_message, skip_access_check: self.required.for_checker };
        reader.read(&self.target(place)?, &ready.selections).await
    }
}

/// The names of the variables that the selections use, for any object that they can be on.
fn used_variables(schema: &EngineSchema, selections: &ParsedSelections) -> HashSet<Name> {
    struct Below<'a> {
        selections: &'a [Selection],
        types: IndexSet<Name>,
    }
    let types_of = |name: &str| {
        let types = schema.rels().possible_object_types(name).ok();
        types.into_iter().flat_map(|types| types.iter().cloned())
    };
    let types = types_of(&selections.type_name).collect();
    let mut todo = vec![Below { selections: &selections.selections, types }];
    let mut used = HashSet::new();
    while let Some(Below { selections: here, types }) = todo.pop() {
        // A fragment is only looked at if it applies to one of the types.
        let that_are = |condition: Option<&Name>| match condition {
            Some(condition) => types_of(condition).filter(|name| types.contains(name)).collect(),
            None => types.clone(),
        };
        for selection in here.iter().filter(|selection| is_included(selection, None).unwrap_or(true)) {
            for directive in directives_of(selection).iter() {
                used.extend(collect_variable_references(AstNode::Directive(directive)));
            }
            let (selections, types): (&[Selection], IndexSet<Name>) = match selection {
                Selection::Field(field) => {
                    for argument in &field.arguments {
                        used.extend(collect_variable_references(AstNode::Value(&argument.value)));
                    }
                    let fields = types.iter().filter_map(|name| schema.schema().type_field(name, &field.name).ok());
                    (&field.selection_set, fields.flat_map(|it| types_of(it.ty.inner_named_type())).collect())
                }
                Selection::InlineFragment(fragment) => {
                    (&fragment.selection_set, that_are(fragment.type_condition.as_ref()))
                }
                Selection::FragmentSpread(spread) => match selections.fragments.get(&spread.fragment_name) {
                    Some(fragment) => (&fragment.selection_set, that_are(Some(&fragment.type_condition))),
                    None => continue,
                },
            };
            if !types.is_empty() {
                todo.push(Below { selections, types });
            }
        }
    }
    used
}

/// Where something is required: a field, or an object with an access check for its type.
#[derive(Clone)]
pub struct RequiringPlace {
    /// The object that the field is on, or that is checked.
    pub object: Object,
    /// The arguments of the field.
    pub arguments: Arc<JsonMap>,
    /// The context for the resolvers of variables.
    pub context: StandardExecutionContext,
    /// What the resolvers of variables gave.
    pub variables: Arc<ResolvedVariables>,
}

/// What the variables resolvers of one field gave. Each runs once, also if several required selection sets use it.
#[derive(Default)]
pub struct ResolvedVariables {
    by_resolver: Mutex<HashMap<usize, Arc<OnceCell<Outcome<JsonMap>>>>>,
}
impl ResolvedVariables {
    /// Where the variables of this resolver are kept. By its address, which stays the same as long as the engine.
    fn of(&self, resolver: &Arc<dyn VariablesResolver>) -> Arc<OnceCell<Outcome<JsonMap>>> {
        let mut all = self.by_resolver.lock().unwrap_or_else(PoisonError::into_inner);
        all.entry(Arc::as_ptr(resolver).cast::<()>() as usize).or_default().clone()
    }
}

/// Counts variables that come from arguments, but that the objects of a list do not share, because others of the same
/// selections come from the object. Fails if they take more memory than all arguments of the operation can.
fn count_copy(request: &RequestState, copied: &JsonMap) -> Outcome<()> {
    let (bytes, maximum) = (json_bytes(copied), request.max_argument_bytes);
    if request.memory.copied_argument_bytes.fetch_add(bytes, Ordering::Relaxed).saturating_add(bytes) <= maximum {
        return Ok(());
    }
    Err(Error::message(format!(
        "The variables of required selections copy more than {maximum} bytes of arguments, because others of them \
         come from a field and each object gets its own"
    )))
}

/// The getter that a resolver calls for what it requires. Without a requirement, reading any field fails.
pub fn getter(
    required: Option<&Requirement>,
    place: &Arc<RequiringPlace>,
    error_message: &'static str,
) -> SyncValueGetter {
    let (required, place) = (required.cloned(), place.clone());
    Arc::new(move || {
        let (required, place) = (required.clone(), place.clone());
        async move {
            match required {
                Some(required) => required.read(&place, error_message).await,
                None => Ok(Reader::empty(place.object.object_type(), error_message)),
            }
        }
        .boxed()
    })
}
