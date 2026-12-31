//! What is wanted of an object, and what has to run for it.
//!
//! A [`Demand`] is a list of selections that all apply to the same object. The first ones usually come from the
//! client. Others come from resolvers and access checks, which can require fields of the object that they work on. Each
//! [`Part`] of the list remembers its [`Origin`], since every origin has variables and fragments of its own.
//!
//! For an object type, a demand gives an [`ObjectPlan`]: the fields to resolve, each once, together with what their
//! resolvers and checks require of the same object, and what those require, until nothing new comes up. All objects of
//! a list share the demand, and so the plan.
//!
//! The response is made from the same demand, but by the names that the client chose, see [`Demand::response`].
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{BuildHasher, Hash, Hasher, RandomState};
use std::sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError};

use apollo_compiler::ast::{self, Directive, Field, FieldDefinition, Selection, Value};
use apollo_compiler::collections::IndexMap;
use apollo_compiler::{Name, Node};
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::extensions::is_parent_field;
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_graphql::values_resolver::argument_values;
use serde_json::Value as JsonValue;

use crate::api::caller::Caller;
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::JsonMap;
use crate::runtime::constraints::{Constraints, Ctx, Resolution};
use crate::runtime::execution::request::RequestState;
use crate::runtime::execution::requirement::Requirement;
use crate::runtime::execution::told;
use crate::runtime::incremental::defer::{Defer, DeferUsage};
use crate::runtime::resolvers::dispatcher::CheckerDispatcher;
use crate::runtime::resolvers::loaders::FieldResolverDispatcher;
use crate::runtime::value::Outcome;

/// Who wrote some selections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asker {
    /// The client.
    Client,
    /// A resolver, for its required selections or for an operation of its own.
    Resolver,
    /// An access check. What it reads is not checked itself. Otherwise a check that reads its own type would never end.
    Checker,
    /// A reference to a root field, which selects just that field. Each alias has a value of its own then.
    Reference,
}

/// Where selections come from, with what they refer to.
pub struct Origin {
    /// Who wrote the selections.
    pub asker: Asker,
    /// The fragments that the selections can spread.
    pub fragments: Arc<FragmentDefinitions>,
    /// The coerced variables. `None` if some of them come from a resolver that did not run yet.
    pub variables: Option<Arc<JsonMap>>,
    /// What the execution of the selections is attributed to.
    pub attribution: ExecutionAttribution,
    /// The resolver that requires the selections, if one does.
    pub caller: Option<Arc<Caller>>,
    /// Whether a `@defer` in the selections has an effect.
    pub defers: bool,
}

/// Some selections as syntax. Cheap to clone.
#[derive(Clone)]
enum Syntax {
    /// Those of an operation or of a required selection set.
    Root(Arc<Vec<Selection>>),
    /// Those below a field.
    Below(Node<Field>),
}

/// Selections on an object, all from one origin. Cheap to clone.
#[derive(Clone)]
pub struct Part {
    syntax: Syntax,
    /// Where the selections come from.
    pub origin: Arc<Origin>,
    /// The `@defer` that the selections are in, if any.
    defer_usage: Option<Arc<DeferUsage>>,
}
impl Part {
    /// The selections of an operation or of a required selection set.
    pub fn root(selections: Vec<Selection>, origin: Arc<Origin>) -> Self {
        Self { syntax: Syntax::Root(Arc::new(selections)), origin, defer_usage: None }
    }
    /// The selections themselves.
    pub fn selections(&self) -> &[Selection] {
        match &self.syntax {
            Syntax::Root(selections) => selections,
            Syntax::Below(field) => &field.selection_set,
        }
    }
}

/// A place where a field is selected.
#[derive(Clone)]
pub struct Occurrence {
    /// The field as it is written there.
    pub field: Node<Field>,
    /// Where the selection comes from.
    pub origin: Arc<Origin>,
    /// The `@defer` that the field is in, if any.
    pub defer_usage: Option<Arc<DeferUsage>>,
}
impl Occurrence {
    /// The selections below the field. `None` if it has none.
    pub fn below(&self) -> Option<Part> {
        let Self { field, origin, defer_usage } = self.clone();
        (!field.selection_set.is_empty()).then(|| Part { syntax: Syntax::Below(field), origin, defer_usage })
    }
}

/// Identifies a value of an object: the field and its coerced arguments. Aliases make no difference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// The name of the field in the schema.
    pub name: Name,
    /// The coerced arguments.
    pub arguments: Arc<JsonMap>,
    /// Tells apart values that must not be shared. Each selection of a mutation runs, also with the same arguments.
    pub own: Option<Name>,
    /// Whether the client asks for something that it must not see. A resolver that wants the same gets it.
    pub is_hidden: bool,
    /// The hash of all that. Each object of a list is asked for the same keys, so it is only made once.
    hash: u64,
}
impl Key {
    fn new(name: Name, arguments: Arc<JsonMap>, own: Option<Name>, is_hidden: bool) -> Self {
        /// Clients choose the arguments, so they must not be able to guess which keys have the same hash.
        static RANDOM: LazyLock<RandomState> = LazyLock::new(RandomState::new);
        let mut state = RANDOM.build_hasher();
        (&name, &own, is_hidden).hash(&mut state);
        hash_fields(&arguments, &mut MAX_HASHED.clone(), &mut state);
        Self { name, arguments, own, is_hidden, hash: state.finish() }
    }
}

/// How many bytes and values of the arguments are hashed. Thousands of objects can have a field with megabytes of them.
const MAX_HASHED: usize = 1024;

impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.hash.hash(state);
    }
}
/// Hashes the start of large arguments, and how long they are. Keys with the same start are then compared.
fn hash_fields<H: Hasher>(fields: &JsonMap, left: &mut usize, state: &mut H) {
    fields.len().hash(state);
    // Equal objects can have their fields in another order. Too many are not sorted.
    if fields.len() > *left {
        return;
    }
    let mut fields: Vec<_> = fields.iter().collect();
    fields.sort_unstable_by_key(|(name, _)| *name);
    for (name, value) in fields {
        hash_text(name, left, state);
        hash_value(value, left, state);
    }
}
fn hash_value<H: Hasher>(value: &JsonValue, left: &mut usize, state: &mut H) {
    if *left == 0 {
        return;
    }
    *left -= 1;
    match value {
        JsonValue::Array(items) => {
            items.len().hash(state);
            items.iter().take(*left).for_each(|item| hash_value(item, left, state));
        }
        JsonValue::Object(fields) => hash_fields(fields, left, state),
        JsonValue::String(text) => hash_text(text, left, state),
        JsonValue::Null | JsonValue::Bool(_) | JsonValue::Number(_) => value.hash(state),
    }
}
fn hash_text<H: Hasher>(text: &str, left: &mut usize, state: &mut H) {
    let start = &text.as_bytes()[..text.len().min(*left)];
    (text.len(), start).hash(state);
    *left -= start.len();
}

/// An access check that has to run, with what it requires.
pub struct PlannedCheck {
    /// Runs the check.
    pub dispatcher: Arc<CheckerDispatcher>,
    /// The data that the check gets, by the names that it chose. `None` if it wants nothing under a name.
    pub required: IndexMap<String, Option<Requirement>>,
}

/// The resolver of a field, with what it requires.
pub struct PlannedResolver {
    /// Runs the resolver.
    pub dispatcher: Arc<FieldResolverDispatcher>,
    /// The resolver as the caller of what it asks for.
    pub caller: Arc<Caller>,
    /// What it requires of the object that the field is on.
    pub object: Option<Requirement>,
    /// What it requires of the query type.
    pub query: Option<Requirement>,
}

/// Selections for a resolver, once somebody asked for them. `None` if the type of the field has no fields.
pub type ToldSelections = OnceLock<Outcome<Option<Arc<dyn EngineSelectionSet>>>>;

/// A field that has to be resolved on an object.
pub struct PlannedField {
    /// Where the value goes.
    pub key: Key,
    /// The field in the schema.
    pub definition: Node<FieldDefinition>,
    /// The first place that selects the field.
    pub selected: Occurrence,
    /// Why the arguments are not valid, if they are not.
    pub failure: Option<Error>,
    /// `None` if the field is passive: its value is in the object that contains it.
    pub resolver: Option<PlannedResolver>,
    /// The access check. `None` if there is none, or if only access checks read the field.
    pub check: Option<Arc<PlannedCheck>>,
    /// Whether the schema has an access check for the field, also if it does not have to run.
    pub is_guarded: bool,
    /// What is wanted of the objects that the field leads to.
    pub below: Arc<Demand>,
    /// Whether the field may only be wanted later, depending on a variable that comes from a resolver.
    pub is_for_later: bool,
    /// See [`told`](Self::told).
    pub told_only_selected: ToldSelections,
    /// See [`told`](Self::told).
    pub told_all: ToldSelections,
}

/// What has to run for one object.
pub struct ObjectPlan {
    /// The fields, each once.
    pub fields: Vec<Arc<PlannedField>>,
    /// Where the fields are in `fields`, without those for later.
    pub index: HashMap<Key, usize>,
    /// The access check of the type. `None` if there is none, or if only access checks read the object.
    pub check: Option<Arc<PlannedCheck>>,
}

/// A field of the response.
pub struct ResponseField {
    /// The name in the response.
    pub name: Name,
    /// Which value of the object it shows.
    pub key: Key,
    /// The field in the schema.
    pub definition: Node<FieldDefinition>,
    /// Where the client selects it. Never empty.
    pub occurrences: Vec<Occurrence>,
    /// What the client selects below it.
    pub below: Arc<Demand>,
}
/// Fields by their name in the response, in the order of the operation.
pub type ResponseFields = IndexMap<Name, Arc<ResponseField>>;

/// The part of the response that shows one object.
#[derive(Default)]
pub struct Response {
    /// The fields.
    pub fields: ResponseFields,
    /// The `@defer`s that start at this object, in the order of the operation.
    pub new_defer_usages: Vec<Arc<DeferUsage>>,
    /// The first `@defer` that is not switched off, also if it has no effect.
    pub enabled_defer: Option<Node<Directive>>,
    /// Whether a field is in a `@defer`.
    pub has_deferred_fields: bool,
}

/// What is wanted of an object. See the documentation of the module.
#[derive(Default)]
pub struct Demand {
    /// The selections.
    pub parts: Vec<Part>,
    /// Selections that depend on a variable which comes from a resolver. They are only wanted once its value is there,
    /// but a selective resolver has to know about them before.
    pub later: Vec<Part>,
    plans: ByType<ObjectPlan>,
    responses: ByType<Response>,
}

/// What selections mean for an object type. Most only meet one type.
pub type ByType<T> = Mutex<Vec<(Name, Arc<T>)>>;

/// What the selections mean for this type. Only made for the first object of the type.
pub fn get_or_make<T>(
    all: &ByType<T>,
    object_type: &GraphQLObjectType,
    make: impl FnOnce() -> Outcome<T>,
) -> Outcome<Arc<T>> {
    let mut all = all.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, known)) = all.iter().find(|(name, _)| *name == object_type.name) {
        return Ok(known.clone());
    }
    let new = Arc::new(make()?);
    all.push((object_type.name.clone(), new.clone()));
    Ok(new)
}

impl Demand {
    /// Whether nothing is wanted.
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }
    /// What these parts want.
    pub fn new(parts: Vec<Part>) -> Arc<Self> {
        Arc::new(Self { parts, ..Self::default() })
    }
    /// The same parts, but it is known that these are wanted later.
    pub fn with_later(&self, later: Vec<Part>) -> Self {
        Self { parts: self.parts.clone(), later, ..Self::default() }
    }
    /// What has to run for an object of this type.
    pub fn plan(&self, request: &RequestState, object_type: &GraphQLObjectType) -> Outcome<Arc<ObjectPlan>> {
        get_or_make(&self.plans, object_type, || Planner::new(request, object_type).plan(self))
    }
    /// How an object of this type looks in the response.
    pub fn response(&self, request: &RequestState, object_type: &GraphQLObjectType) -> Outcome<Arc<Response>> {
        get_or_make(&self.responses, object_type, || self.make_response(request, object_type))
    }

    fn make_response(&self, request: &RequestState, object_type: &GraphQLObjectType) -> Outcome<Response> {
        let mut collector = Collector::new(request, object_type);
        for part in &self.parts {
            collector.collect(part)?;
        }
        let Collector { occurrences, new_defer_usages, enabled_defer, .. } = collector;
        let has_deferred_fields = occurrences.iter().any(|occurrence| occurrence.defer_usage.is_some());
        let mut by_name: IndexMap<Name, Vec<Occurrence>> = IndexMap::default();
        for occurrence in occurrences {
            by_name.entry(occurrence.field.response_name().clone()).or_default().push(occurrence);
        }
        let mut fields = ResponseFields::default();
        for (name, occurrences) in by_name {
            let definition = field_definition(request, object_type, &occurrences[0].field.name)?;
            let ArgumentsOfField { key, .. } = key(request, object_type, &definition, &occurrences[0]);
            let below = Self::new(occurrences.iter().filter_map(Occurrence::below).collect());
            fields.insert(name.clone(), Arc::new(ResponseField { name, key, definition, occurrences, below }));
        }
        Ok(Response { fields, new_defer_usages, enabled_defer, has_deferred_fields })
    }
}

/// A field of an object type in the schema of the request. Also those of the introspection.
pub fn field_definition(
    request: &RequestState,
    object_type: &GraphQLObjectType,
    name: &Name,
) -> Outcome<Node<FieldDefinition>> {
    let definition = request.active_schema.schema().type_field(&object_type.name, name);
    let unknown = |_| Error::message(format!("Unknown field '{name}' for type {}", object_type.name));
    definition.map(|definition| definition.node.clone()).map_err(unknown)
}

/// The key of a field, and what is wrong with its arguments, if anything.
struct ArgumentsOfField {
    key: Key,
    failure: Option<Error>,
}

/// The key of a field that is selected on an object of this type. The variables must be known.
///
/// Arguments that are not valid, such as a null variable for a non-null one, only concern this field. The failure is
/// then a part of the key, under a name that no argument can have.
fn key(
    request: &RequestState,
    object_type: &GraphQLObjectType,
    definition: &FieldDefinition,
    selected: &Occurrence,
) -> ArgumentsOfField {
    let schema = request.active_schema.schema();
    let field = &selected.field;
    let variables = selected.origin.variables.clone().unwrap_or_default();
    let arguments = match definition.arguments.is_empty() {
        true => Ok(JsonMap::new()),
        false => argument_values(schema, &definition.arguments, &field.arguments, &variables),
    };
    let failure = arguments.as_ref().err().cloned();
    let failed = |failure: Error| JsonMap::from_iter([("".into(), failure.to_string().into())]);
    let arguments = Arc::new(arguments.unwrap_or_else(failed));
    let is_from_client = selected.origin.asker == Asker::Client;
    let is_own = request.is_serial(&object_type.name) || selected.origin.asker == Asker::Reference;
    let is_hidden = is_from_client && request.asks_for_hidden_node(object_type, &field.name, &arguments);
    let own = is_own.then(|| field.response_name().clone());
    ArgumentsOfField { key: Key::new(field.name.clone(), arguments, own, is_hidden), failure }
}

/// The key of a field that a resolver or a check reads.
pub fn key_to_read(
    request: &RequestState,
    object_type: &GraphQLObjectType,
    name: Name,
    selection: Name,
    arguments: Arc<JsonMap>,
) -> Key {
    let own = request.is_serial(&object_type.name).then_some(selection);
    Key::new(name, arguments, own, false)
}

/// Finds the fields that selections have on an object type, with the fragments and the conditions in them.
struct Collector<'a> {
    request: &'a RequestState,
    object_type: &'a GraphQLObjectType,
    occurrences: Vec<Occurrence>,
    new_defer_usages: Vec<Arc<DeferUsage>>,
    enabled_defer: Option<Node<Directive>>,
}
impl<'a> Collector<'a> {
    fn new(request: &'a RequestState, object_type: &'a GraphQLObjectType) -> Self {
        Self { request, object_type, occurrences: Vec::new(), new_defer_usages: Vec::new(), enabled_defer: None }
    }

    /// Adds the fields of a part.
    fn collect(&mut self, part: &Part) -> Outcome<()> {
        let origin = &part.origin;
        // Within which `@defer` a fragment was seen. Each time, it adds the same fields.
        let mut visited: HashMap<&Name, HashSet<Option<Defer>>> = HashMap::new();
        // The last one is taken first.
        let mut pending: Vec<(&Selection, Option<Arc<DeferUsage>>)> = Vec::new();
        pending.extend(part.selections().iter().rev().map(|selection| (selection, part.defer_usage.clone())));
        while let Some((selection, usage)) = pending.pop() {
            if !is_included(selection, origin.variables.as_deref())? {
                continue;
            }
            let (selections, type_condition, directives) = match selection {
                Selection::Field(field) => {
                    let (field, origin) = (field.clone(), origin.clone());
                    self.occurrences.push(Occurrence { field, origin, defer_usage: usage });
                    continue;
                }
                Selection::InlineFragment(fragment) => {
                    (&fragment.selection_set, fragment.type_condition.as_ref(), &fragment.directives)
                }
                Selection::FragmentSpread(spread) => {
                    let fragment = fragment(&origin.fragments, &spread.fragment_name)?;
                    (&fragment.selection_set, Some(&fragment.type_condition), &spread.directives)
                }
            };
            if type_condition.is_some_and(|condition| !self.has_type(condition, origin)) {
                continue;
            }
            let new_usage = self.defer_usage(directives.get("defer"), origin, usage.as_ref());
            if let Selection::FragmentSpread(spread) = selection {
                let defers = visited.entry(&spread.fragment_name).or_default();
                let defer = new_usage.as_ref().or(usage.as_ref()).map(|usage| usage.defer.clone());
                // The same `@defer` is only visited once, even if the one around it differs.
                if defers.contains(&None) || !defers.insert(defer) {
                    continue;
                }
            }
            if let Some(new) = new_usage.as_ref().filter(|new| !self.new_defer_usages.contains(*new)) {
                self.new_defer_usages.push(new.clone());
            }
            let usage = new_usage.or(usage);
            pending.extend(selections.iter().rev().map(|selection| (selection, usage.clone())));
        }
        Ok(())
    }

    /// Whether the object type fulfills the condition of a fragment. For the client, only what its schema shows counts.
    fn has_type(&self, condition: &Name, origin: &Origin) -> bool {
        let name = &self.object_type.name;
        let schema = match origin.asker {
            Asker::Client => &self.request.scoped_schema,
            Asker::Resolver | Asker::Checker | Asker::Reference => &self.request.active_schema,
        };
        condition == name || schema.schema().is_subtype(condition, name)
    }

    /// The usage that a `@defer` starts here, inside of the one around it. If another occurrence of the same field
    /// started it already, it is that one, so that the client gets one part for it and not two.
    fn defer_usage(
        &mut self,
        directive: Option<&Node<Directive>>,
        origin: &Origin,
        parent: Option<&Arc<DeferUsage>>,
    ) -> Option<Arc<DeferUsage>> {
        let no_variables = JsonMap::new();
        let variables = origin.variables.as_deref().unwrap_or(&no_variables);
        let directive = directive?;
        if argument_value(directive, "if", variables) == Some(JsonValue::Bool(false)) {
            return None;
        }
        // A subscription refuses it, also if it has no effect.
        self.enabled_defer.get_or_insert_with(|| directive.clone());
        if !origin.defers {
            return None;
        }
        let label = argument_value(directive, "label", variables);
        let defer = Defer::new(label.and_then(|label| label.as_str().map(str::to_owned)), directive.clone());
        let known = self.new_defer_usages.iter().find(|known| known.defer == defer && known.parent.as_ref() == parent);
        Some(known.cloned().unwrap_or_else(|| DeferUsage::new(defer, parent.cloned())))
    }
}

/// Whether `@skip` and `@include` leave the selection in. If the variables are not known, it may be, so it counts.
pub fn is_included(selection: &Selection, variables: Option<&JsonMap>) -> Outcome<bool> {
    let directives = crate::runtime::select::directives_of(selection);
    if directives.is_empty() {
        return Ok(true);
    }
    let conditions = Constraints::Unconstrained.with_directives(directives)?;
    match conditions.solve(Ctx { variables, parent_types: None }) {
        Resolution::Drop => Ok(false),
        Resolution::Unsolved if variables.is_some() => {
            Err(Error::message(format!("Could not collect selection: {}", selection.serialize().no_indent())))
        }
        Resolution::Collect | Resolution::Unsolved => Ok(true),
    }
}

/// The definition of a fragment. Fails if there is none of that name.
pub fn fragment<'a>(fragments: &'a FragmentDefinitions, name: &str) -> Outcome<&'a Node<ast::FragmentDefinition>> {
    let missing = || InvalidArgumentError(format!("Fragment `{name}` is not defined")).into();
    fragments.get(name).ok_or_else(missing)
}

/// The value of a boolean or string argument of a directive, with a variable replaced by its value.
/// `None` if the argument or its variable is missing, or if the value is of another kind.
fn argument_value(directive: &Directive, name: &str, variables: &JsonMap) -> Option<JsonValue> {
    match &**directive.specified_argument_by_name(name)? {
        Value::Variable(variable) => variables.get(variable.as_str()).cloned(),
        Value::Boolean(value) => Some((*value).into()),
        Value::String(value) => Some(value.as_str().into()),
        _ => None,
    }
}

/// A field while the plan is made.
struct Draft {
    definition: Node<FieldDefinition>,
    selected: Occurrence,
    failure: Option<Error>,
    resolver: Option<PlannedResolver>,
    check: Option<Arc<PlannedCheck>>,
    is_guarded: bool,
    parts: Vec<Part>,
    later: Vec<Part>,
    /// Whether only selections for later want the field.
    is_for_later: bool,
}

/// Selections that the planner still has to look at.
struct Todo {
    part: Part,
    is_for_later: bool,
}

/// Makes the plan of an object.
struct Planner<'a> {
    request: &'a RequestState,
    object_type: &'a GraphQLObjectType,
    drafts: IndexMap<Key, Draft>,
    todo: VecDeque<Todo>,
    /// What is only wanted later. Looked at last, so that a field that is wanted now is known by then.
    todo_later: Vec<Todo>,
    /// Fields whose arguments are not known, by their address in the syntax.
    without_arguments: HashSet<usize>,
    /// Fields whose objects were asked what they want of this one, by their address in the syntax.
    asked_below: HashSet<usize>,
}
impl<'a> Planner<'a> {
    fn new(request: &'a RequestState, object_type: &'a GraphQLObjectType) -> Self {
        Self {
            request,
            object_type,
            drafts: IndexMap::default(),
            todo: VecDeque::new(),
            todo_later: Vec::new(),
            without_arguments: HashSet::new(),
            asked_below: HashSet::new(),
        }
    }

    fn plan(mut self, demand: &Demand) -> Outcome<ObjectPlan> {
        self.make_plan(demand)
    }
    fn make_plan(&mut self, demand: &Demand) -> Outcome<ObjectPlan> {
        self.todo.extend(demand.parts.iter().cloned().map(|part| Todo { part, is_for_later: false }));
        self.todo_later.extend(demand.later.iter().cloned().map(|part| Todo { part, is_for_later: true }));
        let is_checked = demand.parts.iter().any(|part| part.origin.asker != Asker::Checker);
        let checker = self.request.dispatcher_registry.type_checkers.get(self.object_type.name.as_str()).cloned();
        let check = checker.filter(|_| is_checked).map(|checker| self.check(checker, Some(&Arc::default()), false));

        while let Some(Todo { part, is_for_later }) = self.todo.pop_front().or_else(|| self.todo_later.pop()) {
            let mut collector = Collector::new(self.request, self.object_type);
            collector.collect(&part)?;
            for occurrence in collector.occurrences {
                self.add_field(occurrence, is_for_later)?;
            }
        }
        let drafts = std::mem::take(&mut self.drafts);
        let fields: Vec<_> = drafts.into_iter().map(|(key, draft)| Arc::new(draft.finish(key))).collect();
        let wanted_now = fields.iter().enumerate().filter(|(_, field)| !field.is_for_later);
        let index = wanted_now.map(|(index, field)| (field.key.clone(), index)).collect();
        Ok(ObjectPlan { fields, index, check })
    }

    /// Adds a field that is selected on the object, with what it requires.
    fn add_field(&mut self, selected: Occurrence, is_for_later: bool) -> Outcome<()> {
        let definition = field_definition(self.request, self.object_type, &selected.field.name)?;
        if selected.origin.variables.is_none() && told::has_variable_arguments(&selected.field) {
            if self.without_arguments.insert(std::ptr::from_ref::<Field>(&selected.field).addr()) {
                self.resolver(&selected, None, true);
            }
            return Ok(());
        }
        let ArgumentsOfField { key, failure } = key(self.request, self.object_type, &definition, &selected);
        if !self.drafts.contains_key(&key) {
            let arguments = failure.is_none().then_some(&key.arguments);
            let resolver = self.resolver(&selected, arguments, is_for_later);
            let guards = &self.request.dispatcher_registry.field_checkers;
            let draft = Draft {
                is_guarded: guards.get(&self.object_type.name, &key.name).is_some(),
                definition: definition.clone(),
                selected: selected.clone(),
                failure: failure.clone(),
                resolver,
                check: None,
                parts: Vec::new(),
                later: Vec::new(),
                is_for_later,
            };
            self.drafts.insert(key.clone(), draft);
        }
        let draft = &self.drafts[&key];
        if draft.is_guarded && draft.check.is_none() && failure.is_none() && selected.origin.asker != Asker::Checker {
            let checker = self.request.dispatcher_registry.field_checkers.get(&self.object_type.name, &key.name);
            let check = checker.cloned().map(|checker| self.check(checker, Some(&key.arguments), is_for_later));
            if !is_for_later {
                self.drafts[&key].check = check;
            }
        }
        let Some(below) = selected.below() else { return Ok(()) };
        let draft = &mut self.drafts[&key];
        if is_for_later { &mut draft.later } else { &mut draft.parts }.push(below.clone());
        if !is_parent_field(&definition) && self.request.dispatcher_registry.has_selective_resolver() {
            self.ask_below(&selected.field, below, definition.ty.inner_named_type())?;
        }
        Ok(())
    }

    /// Adds what the objects in a field want of this one, through a `@parent` field. A selective resolver has to know it
    /// before.
    fn ask_below(&mut self, field: &Node<Field>, below: Part, type_name: &Name) -> Outcome<()> {
        let schema = self.request.active_schema.schema();
        let has_parent = |ty: &&GraphQLObjectType| ty.fields.values().any(|field| is_parent_field(field));
        let types = self.request.active_schema.rels().possible_object_types(type_name)?;
        let types = types.iter().filter_map(|name| schema.get_object(name)).filter(has_parent);
        let types: Vec<_> = types.collect();
        if types.is_empty() || !self.asked_below.insert(std::ptr::from_ref::<Field>(field).addr()) {
            return Ok(());
        }
        let below = Demand::new(vec![below]);
        for object_type in types {
            let mut planner = Planner::new(self.request, object_type);
            planner.asked_below = std::mem::take(&mut self.asked_below);
            let plan = planner.make_plan(&below);
            self.asked_below = planner.asked_below;
            for field in plan?.fields.iter().filter(|field| is_parent_field(&field.definition)) {
                let wanted = field.below.parts.iter().chain(&field.below.later);
                wanted.for_each(|part| self.add_todo(part.clone(), true));
            }
        }
        Ok(())
    }

    fn add_todo(&mut self, part: Part, is_for_later: bool) {
        match is_for_later {
            true => self.todo_later.push(Todo { part, is_for_later }),
            false => self.todo.push_back(Todo { part, is_for_later }),
        }
    }

    /// The resolver of a field, if it has one. Adds what that requires.
    fn resolver(
        &mut self,
        selected: &Occurrence,
        arguments: Option<&Arc<JsonMap>>,
        is_for_later: bool,
    ) -> Option<PlannedResolver> {
        let (type_name, field_name) = (&self.object_type.name, &selected.field.name);
        let dispatcher = self.request.dispatcher_registry.field_resolvers.get(type_name, field_name)?.clone();
        let caller = Arc::new(dispatcher.resolver.metadata().caller(type_name, Some(field_name)));
        let mut require = |required: &Option<Arc<RequiredSelectionSet>>, is_on_query| {
            let required = Requirement::new(self.request, required.as_ref()?, arguments, Some(&caller), is_on_query);
            self.require(&required, arguments, is_for_later);
            Some(required)
        };
        let object = require(&dispatcher.object_selection_set, false);
        let query = require(&dispatcher.query_selection_set, true);
        Some(PlannedResolver { dispatcher, caller, object, query })
    }

    /// An access check. Adds what it requires.
    fn check(
        &mut self,
        dispatcher: Arc<CheckerDispatcher>,
        arguments: Option<&Arc<JsonMap>>,
        is_for_later: bool,
    ) -> Arc<PlannedCheck> {
        let mut all = IndexMap::default();
        for (name, required) in dispatcher.executor.required_selection_sets() {
            let required = required.as_ref().map(|required| {
                let is_on_query = self.request.is_query_type(&required.selections.type_name);
                let required = Requirement::new(self.request, required, arguments, None, is_on_query);
                self.require(&required, arguments, is_for_later);
                required
            });
            all.insert(name.clone(), required);
        }
        Arc::new(PlannedCheck { dispatcher, required: all })
    }

    /// Adds what is required of the object. If a variable comes from a resolver, that is what the resolver of the
    /// variable requires, and the rest is for later. What is required of the query type is asked for when it is needed.
    fn require(&mut self, required: &Requirement, arguments: Option<&Arc<JsonMap>>, is_for_later: bool) {
        match (&required.known, required.is_on_query) {
            (Some(Ok(known)), false) => {
                known.demand.parts.iter().for_each(|part| self.add_todo(part.clone(), is_for_later));
            }
            (Some(_), _) => {}
            (None, is_on_query) => {
                for inner in required.for_variables(self.request, arguments) {
                    self.require(&inner, arguments, is_for_later);
                }
                if !is_on_query {
                    self.add_todo(required.with_unknown_variables(), true);
                }
            }
        }
    }
}

impl Draft {
    fn finish(self, key: Key) -> PlannedField {
        let Self { definition, selected, failure, resolver, check, is_guarded, parts, later, is_for_later } = self;
        let below = Arc::new(Demand { parts, later, ..Demand::default() });
        PlannedField {
            key,
            definition,
            selected,
            failure,
            resolver,
            check,
            is_guarded,
            below,
            is_for_later,
            told_only_selected: OnceLock::new(),
            told_all: OnceLock::new(),
        }
    }
}

impl PlannedField {
    /// The selections below the field, as its resolver or that of a node sees them. `None` if its type has no fields.
    ///
    /// With `needs_all`, they also have what resolvers and access checks below need, because the object that is
    /// returned must have it.
    pub fn told(&self, request: &RequestState, needs_all: bool) -> Outcome<Option<Arc<dyn EngineSelectionSet>>> {
        let type_name = self.definition.ty.inner_named_type();
        let told = if needs_all { &self.told_all } else { &self.told_only_selected };
        told.get_or_init(|| told::selections_for_resolver(request, &self.below, type_name, needs_all)).clone()
    }
    /// The arguments of the field.
    pub fn arguments(&self) -> Outcome<Arc<JsonMap>> {
        match &self.failure {
            Some(failure) => Err(failure.clone()),
            None => Ok(self.key.arguments.clone()),
        }
    }
}
