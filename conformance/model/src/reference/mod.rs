//! Oracle A: executes an operation as the GraphQL specification of October 2021 describes it, plus `@oneOf`.
//!
//! The functions have the names of the algorithms in the specification. They are meant to be compared with its
//! text, so there is no plan, no cache and no concurrency. Nothing here was written after reading the engine.
//!
//! The specification lets an implementation stop early when a null propagates. The reference never does. It
//! executes every field, and it keeps the places that became null, so that `normalize` can allow for it.
pub mod coercion;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;

use serde_json::{Map, Value as JsonValue};

use crate::behaviour::Produced;
use crate::case::{
    Behaviour, Case, Condition, ConditionKind, FieldSelection, InputSpec, InputValue, JsonMap, ObjectId,
    OperationDefinition, OperationKind, Requirement, ResolverSpec, SchemaSpec, Selection, TypeKind, TypeRef,
    VariableSource, WorldValue, MUTATION, QUERY, SUBSCRIPTION,
};
use crate::gen::used_variables;
use crate::scalars::{self, canonical};
use coercion::{coerce_argument_values, coerce_variable_values};

/// One step of a path in the response.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Segment {
    /// A key of an object.
    Key(String),
    /// An index of a list.
    Index(usize),
}
/// A path in the response.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Path(pub Vec<Segment>);
impl Path {
    fn key(&self, key: &str) -> Self {
        self.with(Segment::Key(key.to_owned()))
    }
    fn index(&self, index: usize) -> Self {
        self.with(Segment::Index(index))
    }
    fn with(&self, segment: Segment) -> Self {
        Self(self.0.iter().cloned().chain([segment]).collect())
    }
    /// Whether the path leads through the other one and further.
    pub fn is_below(&self, ancestor: &Self) -> bool {
        self.0.len() > ancestor.0.len() && self.0.starts_with(&ancestor.0)
    }
}
impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|segment| match segment {
            Segment::Key(key) => write!(f, "/{key}"),
            Segment::Index(index) => write!(f, "[{index}]"),
        })
    }
}

/// Why there is an error.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ErrorKind {
    /// The resolver or the data of the field failed.
    Resolver,
    /// A null where the schema excludes it.
    NonNull,
    /// A checker denied access.
    Checker,
    /// The arguments do not fit, once the variables are known.
    Coercion,
    /// The request was rejected before any field was executed.
    Request,
    /// Something that no oracle expects, with its message.
    Other(String),
}

/// A call of a resolver.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    /// The fields in the response that it is for. Only the first one counts if it is optional.
    pub paths: Vec<Path>,
    /// `Type.field`.
    pub coordinate: String,
    /// The coerced arguments.
    pub arguments: JsonMap,
    /// Whether an implementation can do without it, since nobody sees the result.
    pub is_optional: bool,
    /// Whether something may go on without it: the call is for a node or for what is required.
    pub is_detached: bool,
    /// Whether it can be called again: a selective resolver, or the check of a type that something refers to.
    pub is_repeatable: bool,
    /// The object that it is for, if that is below a list and the resolver takes a batch. One call is then enough for
    /// all fields with the same arguments, also if they have different names in the response.
    pub shared_for: Option<String>,
    /// How often the nodes were forgotten before it.
    pub generation: usize,
}

/// The response that the specification describes, and what led to it.
#[derive(Debug, Clone, Default)]
pub struct Response {
    /// `None` if the request was rejected. Otherwise the `data`, which can be null.
    pub data: Option<JsonValue>,
    /// All errors, also those that an implementation may drop.
    pub errors: BTreeSet<(Path, ErrorKind)>,
    /// The places that are null because of something below them.
    pub nulled: BTreeSet<Path>,
    /// The calls of resolvers. Those for the fields of a mutation are in their order.
    pub calls: Vec<Call>,
    /// How often the nodes were forgotten, because a mutation can have changed them.
    pub generation: usize,
    /// The features that had a part in the response. See `coverage`.
    pub features: BTreeMap<&'static str, usize>,
}

/// The size of the largest response that is complete, in features. Nested lists of objects that refer to each other can
/// make one of many gigabytes, so a larger one is cut off, and only good for `Response::is_too_large`.
const LARGEST: usize = 20_000;

impl Response {
    /// Whether it was cut off.
    pub fn is_too_large(&self) -> bool {
        self.features.values().sum::<usize>() > LARGEST
    }
}

/// A null that the position does not allow.
struct Propagates;
type Complete = Result<JsonValue, Propagates>;

/// The merged fields of each response key, in the order of the response.
type GroupedFields<'a> = Vec<(&'a str, Vec<Collected<'a>>)>;
#[derive(Clone, Copy)]
struct Collected<'a> {
    field: &'a FieldSelection,
    /// Whether it was selected inside a fragment.
    in_fragment: bool,
}

fn kind_of_variable(schema: &SchemaSpec, name: &str) -> &'static str {
    match schema.get(name) {
        Some(TypeKind::Enum { .. }) => "variable.enum",
        Some(TypeKind::Input { one_of: true, .. }) => "variable.one_of",
        Some(_) => "variable.input_object",
        None if scalars::CORTENQL.contains(&name) => "variable.custom_scalar",
        None => "variable.scalar",
    }
}

struct Reference<'a> {
    case: &'a Case,
    /// The schema that the client sees. Resolvers see all of that of the case.
    visible: &'a SchemaSpec,
    variables: JsonMap,
    response: Response,
    /// The fields that were fetched, by object, response key and arguments, and the calls for them.
    fetched: HashMap<Place, (Fetched, Option<usize>)>,
    /// What the checkers said about places.
    checked: HashMap<Place, (Verdict, Option<usize>)>,
    /// The calls for nodes.
    nodes: HashMap<ObjectId, usize>,
    /// Where values are that a selective resolver gave. Their objects are never references.
    selected: HashSet<Place>,
    /// Where the query type is that requirements are read from.
    query: Place,
    /// Whether nobody sees what is executed now.
    is_hidden: bool,
    /// Whether a requirement is being read.
    is_required: bool,
}

/// What a checker says. `None` if it allows access.
type Verdict = Option<Denial>;
#[derive(Clone)]
struct Denial {
    kind: ErrorKind,
    /// Whether resolvers can read what is denied.
    is_for_clients_only: bool,
    /// Whether the checker could not read what it requires.
    is_unread: bool,
}

/// A place where an object is: the way to it through fields with their arguments. Each place has its own results.
type Place = String;
/// The place of the outermost list that the place is in. An index is at the end or before the next field, unlike a list
/// in the arguments.
fn outermost_list(place: &str) -> Option<&str> {
    let is_index = |start: usize| {
        let Some((index, rest)) = place[start + 1..].split_once(']') else { return false };
        index.parse::<usize>().is_ok() && (rest.is_empty() || rest.starts_with(['[', '/']))
    };
    place.match_indices('[').map(|(start, _)| start).find(|start| is_index(*start)).map(|start| &place[..start])
}
/// The value of a field before it is completed.
type Fetched = Result<WorldValue, ErrorKind>;
/// Why a resolver cannot read a value.
#[derive(Clone)]
enum Unreadable {
    /// The value is an error.
    Itself(ErrorKind),
    /// A field of an object in it is an error.
    Below(ErrorKind),
}
/// Why a requirement cannot be read.
enum Unread {
    /// Its variables have no value.
    Variables(ErrorKind),
    /// A field has no value.
    Data(ErrorKind),
}
impl Unread {
    fn kind(self) -> ErrorKind {
        let (Self::Variables(kind) | Self::Data(kind)) = self;
        kind
    }
}

/// Executes the request of the case.
pub fn execute(case: &Case) -> Response {
    execute_for(case, &case.schema)
}
/// Executes the request of a client who only sees this part of the schema. It must allow the request.
pub fn execute_for(case: &Case, visible: &SchemaSpec) -> Response {
    let rejected = || {
        let errors = BTreeSet::from([(Path::default(), ErrorKind::Request)]);
        Response { errors, ..Response::default() }
    };
    let Some(operation) = case.operation.selected() else { return rejected() };
    let coerce = |schema| coerce_variable_values(schema, &operation.variables, &case.variables);
    // The client cannot send what it does not see, but resolvers get the defaults of that.
    let Ok(variables) = coerce(visible).and_then(|_| coerce(&case.schema)) else {
        let mut response = rejected();
        response.features.insert("variable.rejected", 1);
        return response;
    };
    let mut reference = Reference {
        case,
        visible,
        variables,
        response: Response::default(),
        fetched: HashMap::new(),
        checked: HashMap::new(),
        nodes: HashMap::new(),
        selected: HashSet::new(),
        query: QUERY.to_owned(),
        is_hidden: false,
        is_required: false,
    };
    reference.note_variables(operation);
    reference.execute_operation(operation);
    reference.response
}

/// What a subscription does that starts.
#[derive(Debug, Clone, Default)]
pub struct Subscribed {
    /// The calls before the first event: the resolver of the field, and its checker.
    pub start: Vec<Call>,
    /// The response to each event. A failure is the last one.
    pub responses: Vec<Response>,
}

/// `Subscribe`: calls the resolver of the field for a stream, and then `ExecuteSubscriptionEvent` for each event in it.
/// Gives an ordinary response if the first of these does not succeed.
pub fn subscribe(case: &Case) -> Result<Subscribed, Box<Response>> {
    let is_resolver = |call: &Call| call.coordinate.starts_with("Subscription.");
    let first = execute(case);
    let fails =
        |resolver: &ResolverSpec| resolver.type_name() == SUBSCRIPTION && matches!(resolver.result, Behaviour::Fail(_));
    if !first.calls.iter().any(is_resolver) || case.resolvers.iter().any(fails) {
        return Err(Box::new(first));
    }
    let is_of_field = |call: &Call| is_resolver(call) || call.coordinate.starts_with("check Subscription.");
    let start = first.calls.into_iter().filter(is_of_field).collect();
    let mut responses = Vec::new();
    for event in &case.events {
        let mut response = execute(&case.at_event(event));
        // The value is in the event. The checker of the field runs again.
        response.calls.retain(|call| !is_resolver(call));
        responses.push(response);
        if matches!(event.result, Behaviour::Fail(_)) {
            break;
        }
    }
    Ok(Subscribed { start, responses })
}

impl<'a> Reference<'a> {
    fn saw(&mut self, feature: &'static str) {
        *self.response.features.entry(feature).or_default() += 1;
    }
    fn saw_if(&mut self, is_seen: bool, feature: &'static str) {
        if is_seen {
            self.saw(feature);
        }
    }
    fn note_variables(&mut self, operation: &OperationDefinition) {
        if self.case.operation.operations.len() > 1 {
            self.saw("operation.by_name");
        }
        for definition in &operation.variables {
            let given = self.case.variables.get(&definition.name);
            self.saw_if(given.is_none() && definition.default.is_some(), "variable.default");
            self.saw_if(given.is_none() && definition.default.is_none(), "variable.absent");
            self.saw_if(given.is_some_and(JsonValue::is_null), "variable.null");
            if let Some(given) = given.filter(|given| !given.is_null()) {
                let is_single = matches!(definition.ty.nullable(), TypeRef::List(_)) && !given.is_array();
                self.saw_if(is_single, "variable.single_for_list");
                self.saw(kind_of_variable(&self.case.schema, definition.ty.name()));
            }
        }
    }

    /// `ExecuteQuery` and `ExecuteMutation`. Fields of a mutation are executed one after another, so the order of the
    /// calls counts, and none is executed after one that makes the data null.
    fn execute_operation(&mut self, operation: &'a OperationDefinition) {
        let root = ObjectId::root(operation.kind.type_name());
        let sets = [(&operation.selections[..], false)];
        let root_fields = self.collect_fields(&root.type_name, &sets).len();
        self.saw_if(operation.kind == OperationKind::Mutation && root_fields > 1, "mutation.serial");
        let data = self.execute_selection_set(&root, &root.type_name.clone(), &sets, &Path::default());
        self.response.data = Some(data.unwrap_or_else(|Propagates| {
            self.saw("propagation.root");
            self.response.nulled.insert(Path::default());
            JsonValue::Null
        }));
    }

    /// `CollectFields`, for all selection sets that are merged here.
    fn collect_fields(&mut self, object: &str, sets: &[(&'a [Selection], bool)]) -> GroupedFields<'a> {
        let (mut visited, mut grouped) = (BTreeSet::new(), Vec::new());
        for (selections, in_fragment) in sets {
            self.collect_into(object, selections, *in_fragment, &mut visited, &mut grouped);
        }
        for (_, fields) in &grouped {
            if fields.len() > 1 {
                self.saw("merge.field");
                let with_selections = fields.iter().filter(|collected| !collected.field.selections.is_empty());
                self.saw_if(with_selections.count() > 1, "merge.selections");
                let in_fragment = fields.iter().filter(|collected| collected.in_fragment).count();
                self.saw_if(in_fragment > 0, "merge.across_fragments");
            }
        }
        grouped
    }
    fn collect_into(
        &mut self,
        object: &str,
        selections: &'a [Selection],
        in_fragment: bool,
        visited: &mut BTreeSet<&'a str>,
        grouped: &mut GroupedFields<'a>,
    ) {
        for selection in selections {
            let conditions = match selection {
                Selection::Field(field) => &field.conditions,
                Selection::Spread { conditions, .. } | Selection::Inline { conditions, .. } => conditions,
            };
            if !self.is_included(conditions) {
                continue;
            }
            match selection {
                Selection::Field(field) => {
                    let collected = Collected { field, in_fragment };
                    match grouped.iter_mut().find(|(key, _)| *key == field.key()) {
                        Some((_, fields)) => fields.push(collected),
                        None => grouped.push((field.key(), vec![collected])),
                    }
                }
                Selection::Spread { fragment, .. } => {
                    if !visited.insert(fragment) {
                        self.saw("spread.repeated");
                        continue;
                    }
                    let case = self.case;
                    // Validation rejects unknown fragments, so there is one.
                    let Some(fragment) = case.operation.fragment(fragment) else { continue };
                    if self.does_fragment_type_apply(object, &fragment.on, "spread.applies", "spread.does_not_apply") {
                        self.collect_into(object, &fragment.selections, true, visited, grouped);
                    }
                }
                Selection::Inline { on, selections, .. } => {
                    let applies = match on {
                        Some(on) => {
                            self.does_fragment_type_apply(object, on, "inline.applies", "inline.does_not_apply")
                        }
                        None => {
                            self.saw("inline.untyped");
                            true
                        }
                    };
                    if applies {
                        self.collect_into(object, selections, true, visited, grouped);
                    }
                }
            }
        }
    }
    fn is_included(&mut self, conditions: &[Condition]) -> bool {
        // "If skipDirective's if argument is true or is a variable in variableValues with the value true."
        let is_true = |value: &InputValue| match value {
            InputValue::Variable(name) => self.variables.get(name) == Some(&JsonValue::Bool(true)),
            value => *value == InputValue::Boolean(true),
        };
        let is_included =
            conditions.iter().all(|condition| is_true(&condition.value) == (condition.kind == ConditionKind::Include));
        for condition in conditions {
            let is_variable = matches!(condition.value, InputValue::Variable(_));
            self.saw(match (condition.kind, is_variable) {
                (ConditionKind::Skip, false) => "skip.literal",
                (ConditionKind::Skip, true) => "skip.variable",
                (ConditionKind::Include, false) => "include.literal",
                (ConditionKind::Include, true) => "include.variable",
            });
        }
        self.saw_if(conditions.len() > 1, "condition.both");
        self.saw_if(!conditions.is_empty() && is_included, "condition.kept");
        self.saw_if(!is_included, "condition.left_out");
        is_included
    }
    /// `DoesFragmentTypeApply`
    fn does_fragment_type_apply(&mut self, object: &str, on: &str, yes: &'static str, no: &'static str) -> bool {
        // A client cannot learn that an object has a type that is hidden from it.
        let schema = if self.is_required { &self.case.schema } else { self.visible };
        let applies = schema.is_possible(on, object);
        self.saw(if applies { yes } else { no });
        self.saw_if(applies && on != object, "condition.on_abstract_type");
        applies
    }

    /// `ExecuteSelectionSet`
    fn execute_selection_set(
        &mut self,
        object: &ObjectId,
        place: &Place,
        sets: &[(&'a [Selection], bool)],
        path: &Path,
    ) -> Complete {
        let mut result = Ok(Map::new());
        if self.response.is_too_large() {
            return result.map(JsonValue::Object);
        }
        for (key, fields) in self.collect_fields(&object.type_name, sets) {
            if object.type_name == MUTATION && result.is_err() {
                self.saw("mutation.stops");
                break;
            }
            let value = self.execute_field(object, place, &fields, &path.key(key));
            match (&mut result, value) {
                (Ok(data), Ok(value)) => {
                    data.insert(key.to_owned(), value);
                }
                (result, Err(Propagates)) => *result = Err(Propagates),
                (Err(Propagates), Ok(_)) => {}
            }
        }
        result.map(JsonValue::Object)
    }

    /// `ExecuteField`
    fn execute_field(&mut self, object: &ObjectId, place: &Place, fields: &[Collected<'a>], path: &Path) -> Complete {
        let field = fields[0].field;
        self.saw_if(field.alias.is_some(), "alias");
        if field.name == "__typename" {
            self.saw("typename");
            return Ok(object.type_name.as_str().into());
        }
        let case = self.case;
        let definition = case.schema.field(&object.type_name, &field.name).expect("the operation is valid");
        for (_, value) in &field.arguments {
            self.note_argument(value, true);
        }
        let arguments = match coerce_argument_values(&case.schema, definition, field, &self.variables) {
            Ok(arguments) => arguments,
            Err(_) => return self.handle_field_error(&definition.ty, path, ErrorKind::Coercion),
        };
        let is_defaulted = |argument: &crate::case::InputSpec| {
            argument.default.is_some() && !field.arguments.iter().any(|(name, _)| *name == argument.name)
        };
        self.saw_if(definition.arguments.iter().any(is_defaulted), "argument.default");
        let own = format!("{place}/{}:{}{}", field.key(), field.name, canonical(&arguments.clone().into()));
        let check = |this: &mut Self| this.check_field(object, place, &own, &field.name, &arguments, path);
        // Only the checkers of mutations and subscriptions run before the resolver, which must not run if they deny
        // access.
        let mut denial = None;
        let is_checked_first = object.type_name == MUTATION || object.type_name == SUBSCRIPTION;
        if object.type_name == MUTATION {
            self.query = format!("{own}?before");
        }
        if is_checked_first {
            denial = check(self);
            if let Some(denial) = denial {
                self.saw(if object.type_name == MUTATION { "checker.mutation" } else { "checker.subscription" });
                self.forget_nodes();
                return self.handle_field_error(&definition.ty, path, denial.kind);
            }
        }
        let value = self.fetch(object, place, &own, &field.name, &arguments, path);
        if object.type_name == MUTATION {
            // It can have changed everything, so nothing that was read before is used again.
            self.query = format!("{own}?after");
            self.forget_nodes();
        }
        let value = match value {
            Ok(value) => value,
            Err(kind) => {
                self.saw("failure");
                // A client without access does not learn why the field failed.
                let denial = if is_checked_first { None } else { check(self) };
                self.saw_if(denial.is_some(), "checker.hides_failure");
                return self.handle_field_error(&definition.ty, path, denial.map_or(kind, |denial| denial.kind));
            }
        };
        if !is_checked_first {
            denial = check(self);
        }
        let denial = self.check_value(&value, &own, denial, path);
        self.complete_unless_denied(denial, &definition.ty, &value, fields, &own, path)
    }
    /// The value of a denied field is not seen, but what is below it may be executed.
    fn complete_unless_denied(
        &mut self,
        denial: Verdict,
        ty: &TypeRef,
        value: &WorldValue,
        fields: &[Collected<'a>],
        place: &Place,
        path: &Path,
    ) -> Complete {
        let Some(denial) = denial else { return self.complete_value(ty, value, fields, place, path) };
        if let WorldValue::Object(object) = value {
            // It is loaded all the same.
            let _ = self.hidden(|this| this.refer(object, place, path).and(this.load(object, path)));
        }
        let _ = self.hidden(|this| this.complete_value(ty, value, fields, place, path));
        self.saw("checker.denies");
        self.handle_field_error(ty, path, denial.kind)
    }

    /// Executes something without errors. The calls can be missing.
    fn hidden<T>(&mut self, execute: impl FnOnce(&mut Self) -> T) -> T {
        let (errors, nulled) = (self.response.errors.clone(), self.response.nulled.clone());
        let was_hidden = std::mem::replace(&mut self.is_hidden, true);
        let result = execute(self);
        self.is_hidden = was_hidden;
        (self.response.errors, self.response.nulled) = (errors, nulled);
        result
    }
    fn call(&mut self, coordinate: String, arguments: &JsonMap, path: &Path) -> usize {
        let (path, arguments) = (path.clone(), arguments.clone());
        let is_detached = self.is_required || !coordinate.contains('.') || coordinate.starts_with("check ");
        let case = self.case;
        let is_selective = match coordinate.split_once('.') {
            Some((type_name, field)) => case.resolver(type_name, field).is_some_and(|resolver| resolver.is_selective),
            None => case.node(&coordinate).is_some_and(|node| node.is_selective),
        };
        self.saw_if(is_selective, "selective");
        // A reference checks the type of its root field too. Upstream: `FieldResolver.resolveShallowFieldResult`
        let is_type_check = coordinate.starts_with("check ") && !coordinate.contains('.');
        let is_repeatable = is_selective || case.is_by_reference && is_type_check;
        let is_optional = self.is_hidden;
        self.response.calls.push(Call {
            paths: vec![path],
            coordinate,
            arguments,
            is_optional,
            is_detached,
            is_repeatable,
            shared_for: None,
            generation: self.response.generation,
        });
        self.response.calls.len() - 1
    }
    /// Nodes are loaded again from here on.
    fn forget_nodes(&mut self) {
        self.nodes.clear();
        self.response.generation += 1;
    }
    fn call_again(&mut self, call: usize, path: &Path) {
        let call = &mut self.response.calls[call];
        if self.is_hidden {
            return;
        }
        if std::mem::take(&mut call.is_optional) {
            call.paths.clear();
        }
        call.paths.push(path.clone());
    }

    /// The value that a resolver or the object gives. A place is fetched once.
    fn fetch(
        &mut self,
        object: &ObjectId,
        place: &Place,
        own: &Place,
        field: &str,
        arguments: &JsonMap,
        path: &Path,
    ) -> Fetched {
        if let Some((fetched, call)) = self.fetched.get(own).cloned() {
            self.saw("fetched_before");
            call.into_iter().for_each(|call| self.call_again(call, path));
            return fetched;
        }
        let case = self.case;
        let type_name = &object.type_name;
        let (produced, call) = if case.has_resolver(type_name, field) {
            let requires = case.resolver(type_name, field).map(|resolver| &resolver.requires);
            let is_mutation = type_name == MUTATION;
            let read = match requires {
                // A mutation asks with a subquery, which has its own results.
                // Upstream: `StandardEngine.resolveSelectionSet`
                Some(requires) if is_mutation && !requires.is_empty() => {
                    self.saw("subquery");
                    self.forget_nodes();
                    let outer = std::mem::replace(&mut self.query, format!("{own}?"));
                    let read = self.read_requirement(requires, object, place, arguments, true, path);
                    self.query = outer;
                    read
                }
                Some(requires) => self.read_requirement(requires, object, place, arguments, true, path),
                None => Ok(JsonMap::new()),
            };
            self.saw("resolver");
            self.saw_if(read.is_err(), "requires.failed");
            // Without the variables, the resolver is not called.
            let is_called = is_mutation || !matches!(read, Err(Unread::Variables(_)));
            let call = is_called.then(|| self.call(format!("{type_name}.{field}"), arguments, path));
            if let Some(call) = call {
                self.response.calls[call].shared_for = self.shared_for(object, place, field);
            }
            let produced = read.map(|read| case.resolve(type_name, field, arguments, &read)).map_err(Unread::kind);
            (produced, call)
        } else {
            self.saw("data");
            // The reference to a node has its id. Everything else has to be loaded.
            let loaded = if field == "id" { Ok(()) } else { self.load(object, path) };
            (loaded.map(|()| case.read(object, field)), None)
        };
        let fetched = produced.and_then(|(produced, timing)| {
            self.saw_if(!timing.is_ready(), "timing.later");
            match produced {
                Produced::Value(value) => Ok(value),
                Produced::Failed(_) => Err(ErrorKind::Resolver),
            }
        });
        let is_selected = match case.resolver(type_name, field) {
            Some(resolver) => resolver.is_selective,
            None => !case.has_resolver(type_name, field) && self.is_selected(object, place),
        };
        if is_selected {
            self.selected.insert(own.clone());
        }
        self.fetched.insert(own.clone(), (fetched.clone(), call));
        fetched
    }
    /// See [`Call::shared_for`]. The engine loads what is below a list at once, and everybody who reads the same field
    /// of the same object there gets that value.
    fn shared_for(&self, object: &ObjectId, place: &Place, field: &str) -> Option<String> {
        let resolver = self.case.resolver(&object.type_name, field)?;
        if !resolver.is_batching || resolver.is_selective {
            return None;
        }
        let list = outermost_list(place)?;
        Some(format!("{}({}) in {list}", object.type_name, object.id))
    }
    /// Whether the object at the place is from a selective resolver.
    fn is_selected(&self, object: &ObjectId, place: &Place) -> bool {
        match self.case.node(&object.type_name) {
            Some(node) => node.is_selective,
            // Without the indexes of the item.
            None => self.selected.contains(place.trim_end_matches(|c: char| c.is_ascii_digit() || "[]".contains(c))),
        }
    }
    /// Resolves the object if it is a reference to a root field. The type of that field is checked as for a resolver,
    /// so that nobody can read what is denied, not even a checker. Upstream: `FieldResolver.resolveShallowFieldResult`
    fn refer(&mut self, object: &ObjectId, place: &Place, path: &Path) -> Result<(), ErrorKind> {
        let case = self.case;
        if !case.is_by_reference || case.node(&object.type_name).is_some() || self.is_selected(object, place) {
            return Ok(());
        }
        // References to one object share the root field, and with it the check.
        let own = format!("{}/{}({}):", self.query, object.type_name, object.id);
        match self.check(&object.type_name, object, place, &own, &JsonMap::new(), path) {
            Some(denial) if !denial.is_for_clients_only => Err(denial.kind),
            _ => Ok(()),
        }
    }
    /// Loads a node. Other objects are there.
    fn load(&mut self, object: &ObjectId, path: &Path) -> Result<(), ErrorKind> {
        let Some(node) = self.case.node(&object.type_name) else { return Ok(()) };
        self.saw("node");
        if let Some(call) = self.nodes.get(object).copied() {
            self.saw("node.again");
            self.call_again(call, path);
        } else {
            let arguments = JsonMap::from_iter([("id".to_owned(), object.id.as_str().into())]);
            let call = self.call(object.type_name.clone(), &arguments, path);
            self.nodes.insert(object.clone(), call);
        }
        let is_missing = node.missing.contains(&object.id);
        self.saw_if(is_missing, "node.missing");
        if is_missing {
            Err(ErrorKind::Resolver)
        } else {
            Ok(())
        }
    }

    /// Reads what a resolver or a checker requires. Everything is fetched, also after a failure.
    fn read_requirement(
        &mut self,
        requires: &'a Requirement,
        object: &ObjectId,
        place: &Place,
        arguments: &JsonMap,
        is_checked: bool,
        path: &Path,
    ) -> Result<JsonMap, Unread> {
        let was_required = std::mem::replace(&mut self.is_required, true);
        let before: Vec<_> = self.response.calls.iter().map(|call| (call.is_optional, call.paths.len())).collect();
        let read = self.read_all(requires, object, place, arguments, is_checked, path);
        if read.is_err() {
            // Nothing waits for the rest, so the response can be there before it.
            let before = before.into_iter().chain(std::iter::repeat((true, 1)));
            for (call, (is_optional, paths)) in self.response.calls.iter_mut().zip(before) {
                call.is_optional = is_optional;
                call.paths.truncate(paths);
            }
        }
        self.is_required = was_required;
        read
    }
    fn read_all(
        &mut self,
        requires: &'a Requirement,
        object: &ObjectId,
        place: &Place,
        arguments: &JsonMap,
        is_checked: bool,
        path: &Path,
    ) -> Result<JsonMap, Unread> {
        let mut read = Vec::new();
        for (name, selections) in [("object", &requires.object), ("query", &requires.query)] {
            if selections.is_empty() {
                continue;
            }
            self.saw(if name == "object" { "requires.object" } else { "requires.query" });
            let type_name = if name == "object" { &object.type_name } else { "Query" };
            let data =
                match self.variables_for(type_name, selections, requires, object, place, arguments, is_checked, path) {
                    Err(kind) => Err(Unread::Variables(kind)),
                    Ok(variables) => {
                        let outer = std::mem::replace(&mut self.variables, variables);
                        let sets = [(&selections[..], false)];
                        let data = match name {
                            "object" => self.read(object, place, &sets, is_checked, path),
                            _ => {
                                let place = self.query.clone();
                                self.read(&ObjectId::root(QUERY), &place, &sets, is_checked, path)
                            }
                        };
                        self.variables = outer;
                        data.map_err(Unread::Data)
                    }
                };
            read.push((name, data));
        }
        // All variables are needed before any data is read.
        if let Some(at) = read.iter().position(|(_, data)| matches!(data, Err(Unread::Variables(_)))) {
            read.swap(0, at);
        }
        read.into_iter().map(|(name, read)| Ok((name.to_owned(), read?.into()))).collect()
    }
    /// The variables that one set of selections uses.
    #[allow(clippy::too_many_arguments)]
    fn variables_for(
        &mut self,
        type_name: &str,
        selections: &[Selection],
        requires: &'a Requirement,
        object: &ObjectId,
        place: &Place,
        arguments: &JsonMap,
        is_checked: bool,
        path: &Path,
    ) -> Result<JsonMap, ErrorKind> {
        let used = used_variables(&without_dead(&self.case.schema, &[type_name], selections), &[]);
        let (mut variables, mut definitions, mut failure) = (JsonMap::new(), Vec::new(), None);
        for variable in requires.variables.iter().filter(|variable| used.contains(&variable.name)) {
            self.saw("requires.variable");
            let value = match &variable.from {
                VariableSource::Argument(name) => arguments.get(name).cloned(),
                VariableSource::Object(key) => {
                    let is_it =
                        |selection: &&Selection| matches!(selection, Selection::Field(field) if field.key() == key);
                    let source = requires.object.iter().find(is_it).map(std::slice::from_ref).unwrap_or_default();
                    match self.read(object, place, &[(source, false)], is_checked, path) {
                        Ok(mut data) => data.shift_remove(key),
                        Err(kind) => {
                            failure.get_or_insert(kind);
                            None
                        }
                    }
                }
            };
            let (name, ty) = (variable.name.clone(), variable.ty.clone());
            // Without the argument, the variable has no value either. Upstream: null
            let value = value.or_else(|| matches!(variable.from, VariableSource::Object(_)).then(JsonValue::default));
            variables.extend(value.map(|value| (name.clone(), value)));
            definitions.push(InputSpec { name, ty, default: None });
        }
        if let Some(kind) = failure {
            return Err(kind);
        }
        if object.type_name == MUTATION {
            // Those of a subquery are used as they are.
            return Ok(variables);
        }
        // Upstream: `FieldExecutionHelpers.resolveVariables`. Arguments are coerced once more.
        coerce_variable_values(&self.case.schema, &definitions, &variables).map_err(|_| ErrorKind::Coercion)
    }
    /// The data of an object as a resolver sees it: values are not completed, and the first failure counts.
    /// Upstream: `SyncEngineObjectDataFactory`
    fn read(
        &mut self,
        object: &ObjectId,
        place: &Place,
        sets: &[(&'a [Selection], bool)],
        is_checked: bool,
        path: &Path,
    ) -> Result<JsonMap, ErrorKind> {
        let case = self.case;
        let mut result = Ok(JsonMap::new());
        for (key, fields) in self.collect_fields(&object.type_name, sets) {
            let field = fields[0].field;
            let Some(definition) = case.schema.field(&object.type_name, &field.name) else {
                // It is `__typename`.
                let type_name = object.type_name.as_str().into();
                result
                    .iter_mut()
                    .for_each(|data: &mut JsonMap| drop(data.insert(key.to_owned(), JsonValue::clone(&type_name))));
                continue;
            };
            let value = match coerce_argument_values(&case.schema, definition, field, &self.variables) {
                Err(_) => Err(ErrorKind::Coercion),
                Ok(arguments) => {
                    let own = format!("{place}/{key}:{}{}", field.name, canonical(&arguments.clone().into()));
                    let value = self.fetch(object, place, &own, &field.name, &arguments, path);
                    let denial = self.check_for_reader(is_checked, |this| {
                        this.check_field(object, place, &own, &field.name, &arguments, path)
                    });
                    let hides = |denial: &Denial| !denial.is_for_clients_only;
                    let value = match (value, &denial) {
                        (Err(_), Some(denial)) if hides(denial) => Err(denial.kind.clone()),
                        (value, _) => value,
                    };
                    value.and_then(|value| {
                        let of_value =
                            self.check_for_reader(is_checked, |this| this.check_value(&value, &own, denial, path));
                        self.read_unless_denied(of_value, &definition.ty, &value, &fields, &own, is_checked, path)
                            .map_err(|(Unreadable::Itself(kind) | Unreadable::Below(kind))| kind)
                    })
                }
            };
            match (&mut result, value) {
                (Ok(data), Ok(value)) => {
                    data.insert(key.to_owned(), value);
                }
                (Ok(_), Err(kind)) => result = Err(kind),
                (Err(_), _) => {}
            }
        }
        result
    }
    fn check_for_reader(&mut self, is_checked: bool, check: impl FnOnce(&mut Self) -> Verdict) -> Verdict {
        if is_checked {
            check(self)
        } else {
            // The check may run, but its result does not matter.
            self.hidden(check);
            None
        }
    }
    fn read_unless_denied(
        &mut self,
        denial: Verdict,
        ty: &TypeRef,
        value: &WorldValue,
        fields: &[Collected<'a>],
        place: &Place,
        is_checked: bool,
        path: &Path,
    ) -> Result<JsonValue, Unreadable> {
        if let Some(denial) = denial {
            self.saw(if denial.is_for_clients_only { "checker.lets_resolver_read" } else { "checker.denies_resolver" });
            if !denial.is_for_clients_only {
                let _ = self.hidden(|this| this.read_unless_denied(None, ty, value, fields, place, is_checked, path));
                return Err(Unreadable::Itself(denial.kind));
            }
        }
        match value {
            // Neither a checker nor a resolver may take it for a value.
            WorldValue::Null if ty.is_non_null() => {
                self.saw("required.forbidden_null");
                Err(Unreadable::Itself(ErrorKind::NonNull))
            }
            WorldValue::Null => Ok(JsonValue::Null),
            WorldValue::Scalar(value) => Ok(value.clone()),
            WorldValue::List(items) => {
                let item_type = match ty.nullable() {
                    TypeRef::List(item_type) => item_type,
                    other => other,
                };
                let mut read = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    let own = format!("{place}[{index}]");
                    let denial = self.check_for_reader(is_checked, |this| this.check_value(item, &own, None, path));
                    read.push(self.read_unless_denied(denial, item_type, item, fields, &own, is_checked, path));
                }
                // A list with an item that is an error is one too. That something in an item fails is only seen later.
                if let Some(Err(itself)) = read.iter().find(|item| matches!(item, Err(Unreadable::Itself(_)))) {
                    return Err(itself.clone());
                }
                read.into_iter().collect::<Result<Vec<_>, _>>().map(JsonValue::Array)
            }
            WorldValue::Object(object) => {
                let sets: Vec<_> =
                    fields.iter().map(|collected| (&collected.field.selections[..], collected.in_fragment)).collect();
                // With `is_checked`, the check of the type was made before.
                let referred = if is_checked { Ok(()) } else { self.refer(object, place, path) };
                if let Err(kind) = self.load(object, path).and(referred) {
                    let _ = self.hidden(|this| this.read(object, place, &sets, is_checked, path));
                    return Err(Unreadable::Itself(kind));
                }
                self.read(object, place, &sets, is_checked, path).map(JsonValue::Object).map_err(Unreadable::Below)
            }
        }
    }

    fn check_field(
        &mut self,
        object: &ObjectId,
        place: &Place,
        own: &Place,
        field: &str,
        arguments: &JsonMap,
        path: &Path,
    ) -> Verdict {
        self.check(&format!("{}.{field}", object.type_name), object, place, own, arguments, path)
    }
    /// Combines what the checker of a field said with the one of the type, if the value is an object.
    fn check_value(&mut self, value: &WorldValue, place: &Place, of_field: Verdict, path: &Path) -> Verdict {
        let WorldValue::Object(object) = value else { return of_field };
        let own = format!("{place}:");
        let check = |this: &mut Self| this.check(&object.type_name, object, place, &own, &JsonMap::new(), path);
        let of_type = match &of_field {
            // Nothing waits for it then.
            Some(denial) if denial.is_unread => self.hidden(check),
            _ => check(self),
        };
        match (of_field, of_type) {
            (Some(field), Some(ty)) => {
                self.saw("checker.both");
                // Upstream: `AccessCheckRunner.combineWithTypeCheck`. A checker that fails wins over one that denies,
                // and the one of the field over the one of the type.
                let is_for_clients_only = field.is_for_clients_only && ty.is_for_clients_only;
                let kind = if field.is_unread { field.kind } else { ty.kind };
                Some(Denial { kind, is_for_clients_only, is_unread: field.is_unread || ty.is_unread })
            }
            (of_field, of_type) => of_field.or(of_type),
        }
    }
    fn check(
        &mut self,
        on: &str,
        object: &ObjectId,
        place: &Place,
        own: &Place,
        arguments: &JsonMap,
        path: &Path,
    ) -> Verdict {
        let checker = self.case.checker(on)?;
        if let Some((verdict, call)) = self.checked.get(own).cloned() {
            call.into_iter().for_each(|call| self.call_again(call, path));
            return verdict;
        }
        let read = self.read_requirement(&checker.requires, object, place, arguments, false, path);
        let is_called = !matches!(read, Err(Unread::Variables(_)));
        let call = is_called.then(|| self.call(format!("check {on}"), arguments, path));
        let verdict = match read {
            Err(unread) => Some(Denial { kind: unread.kind(), is_for_clients_only: false, is_unread: true }),
            Ok(read) => checker.denies(arguments, &read).then_some(Denial {
                kind: ErrorKind::Checker,
                is_for_clients_only: checker.is_for_clients_only,
                is_unread: false,
            }),
        };
        self.saw(if verdict.is_some() { "checker.denied" } else { "checker.allowed" });
        self.checked.insert(own.clone(), (verdict.clone(), call));
        verdict
    }
    fn note_argument(&mut self, value: &InputValue, is_whole: bool) {
        match value {
            InputValue::Variable(name) => {
                self.saw(if is_whole { "argument.variable" } else { "argument.nested_variable" });
                self.saw_if(!self.variables.contains_key(name), "argument.absent_variable");
            }
            InputValue::Null => self.saw("argument.null"),
            InputValue::List(items) => {
                self.saw("argument.list");
                items.iter().for_each(|item| self.note_argument(item, false));
            }
            InputValue::Object(fields) => {
                self.saw("argument.object");
                fields.iter().for_each(|(_, value)| self.note_argument(value, false));
            }
            _ => self.saw("argument.literal"),
        }
    }

    /// "Handling Field Errors": the error is added once, and a null takes the place of the value, or the error
    /// propagates.
    fn handle_field_error(&mut self, ty: &TypeRef, path: &Path, kind: ErrorKind) -> Complete {
        self.response.errors.insert((path.clone(), kind));
        if ty.is_non_null() {
            Err(Propagates)
        } else {
            Ok(JsonValue::Null)
        }
    }

    /// `CompleteValue`
    fn complete_value(
        &mut self,
        ty: &TypeRef,
        value: &WorldValue,
        fields: &[Collected<'a>],
        place: &Place,
        path: &Path,
    ) -> Complete {
        if *value == WorldValue::Null {
            return if ty.is_non_null() {
                self.saw("null.not_allowed");
                self.handle_field_error(ty, path, ErrorKind::NonNull)
            } else {
                self.saw("null.allowed");
                Ok(JsonValue::Null)
            };
        }
        let completed = match (ty.nullable(), value) {
            (TypeRef::List(item_type), WorldValue::List(items)) => {
                self.saw("list");
                self.saw_if(matches!(item_type.nullable(), TypeRef::List(_)), "list.nested");
                let mut completed = Ok(Vec::new());
                for (index, item) in items.iter().enumerate() {
                    let (place, path) = (format!("{place}[{index}]"), path.index(index));
                    let denial = self.check_value(item, &place, None, &path);
                    let item = self.complete_unless_denied(denial, item_type, item, fields, &place, &path);
                    match (&mut completed, item) {
                        (Ok(completed), Ok(item)) => completed.push(item),
                        (completed, Err(Propagates)) => *completed = Err(Propagates),
                        (Err(Propagates), Ok(_)) => {}
                    }
                }
                self.saw_if(completed.is_err(), "propagation.from_list_item");
                completed.map(JsonValue::Array)
            }
            (TypeRef::Named(name), WorldValue::Object(object)) if self.case.schema.is_composite(name) => {
                // `ResolveAbstractType`: "If objectType is not a possible type of fieldType, raise a field error."
                if !self.case.schema.is_possible(name, &object.type_name) {
                    self.saw("result.impossible_type");
                    return self.handle_field_error(ty, path, ErrorKind::Coercion);
                }
                self.saw_if(*name != object.type_name, "abstract_type");
                let sets: Vec<_> =
                    fields.iter().map(|collected| (&collected.field.selections[..], collected.in_fragment)).collect();
                if !self.visible.is_possible(name, &object.type_name) {
                    self.saw("result.hidden_type");
                    let _ = self.hidden(|this| {
                        let _ = this.load(object, path);
                        this.execute_selection_set(object, place, &sets, path)
                    });
                    return self.handle_field_error(ty, path, ErrorKind::Coercion);
                }
                if let Err(kind) = self.load(object, path) {
                    // Fields with resolvers do not need the node.
                    let _ = self.hidden(|this| this.execute_selection_set(object, place, &sets, path));
                    return self.handle_field_error(ty, path, kind);
                }
                let completed = self.execute_selection_set(object, place, &sets, path);
                self.saw_if(completed.is_err(), "propagation.from_field");
                completed
            }
            (TypeRef::Named(name), WorldValue::Scalar(value)) if !self.case.schema.is_composite(name) => {
                let converted = match self.visible.get(name) {
                    Some(TypeKind::Enum { values }) => {
                        let is_known = value.as_str().is_some_and(|value| values.iter().any(|known| known == value));
                        is_known.then(|| value.clone())
                    }
                    _ => scalars::to_response(name, value),
                };
                let Some(converted) = converted else {
                    self.saw("result.does_not_fit");
                    return self.handle_field_error(ty, path, ErrorKind::Coercion);
                };
                self.saw_if(scalars::CORTENQL.contains(&name.as_str()), "result.custom_scalar");
                self.saw_if(converted != *value, "result.converted");
                Ok(converted)
            }
            _ => {
                self.saw("result.other_kind");
                return self.handle_field_error(ty, path, ErrorKind::Coercion);
            }
        };
        match completed {
            Err(Propagates) if !ty.is_non_null() => {
                self.response.nulled.insert(path.clone());
                Ok(JsonValue::Null)
            }
            Err(Propagates) => {
                self.saw("propagation.further");
                Err(Propagates)
            }
            completed => completed,
        }
    }
}

#[cfg(test)]
mod tests;

/// The selections on an object of one of these types, without those that are never included and those on types that
/// the object cannot have. The variables of these are not needed.
fn without_dead(schema: &SchemaSpec, types: &[&str], selections: &[Selection]) -> Vec<Selection> {
    let is_dead = |conditions: &[Condition]| {
        conditions.iter().any(|condition| condition.value == InputValue::Boolean(condition.kind == ConditionKind::Skip))
    };
    let mut kept = Vec::new();
    for selection in selections {
        let mut selection = selection.clone();
        let (conditions, selections, types) = match &mut selection {
            Selection::Field(FieldSelection { name, conditions, selections, .. }) => {
                let field = types.iter().find_map(|type_name| schema.field(type_name, name));
                let below = field.map(|field| schema.possible_types(field.ty.name())).unwrap_or_default();
                (conditions, selections, below)
            }
            Selection::Inline { on, conditions, selections } => {
                let is_possible = |ty: &&&str| on.as_ref().is_none_or(|on| schema.is_possible(on, ty));
                let types: Vec<_> = types.iter().filter(is_possible).copied().collect();
                if types.is_empty() {
                    continue;
                }
                (conditions, selections, types)
            }
            Selection::Spread { .. } => unreachable!("required selections have no named fragments"),
        };
        if !is_dead(conditions) {
            *selections = without_dead(schema, &types, selections);
            kept.push(selection);
        }
    }
    kept
}
