//! Oracle A: executes an operation as the GraphQL specification of October 2021 describes it, plus `@oneOf`.
//!
//! The functions have the names of the algorithms in the specification. They are meant to be compared with its
//! text, so there is no plan, no cache and no concurrency. Nothing here was written after reading the engine.
//!
//! The specification lets an implementation stop early when a null propagates. The reference never does. It
//! executes every field, and it keeps the places that became null, so that `normalize` can allow for it.
pub mod coercion;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde_json::{Map, Value as JsonValue};

use crate::behaviour::Produced;
use crate::case::{
    Case, Condition, ConditionKind, FieldSelection, InputValue, JsonMap, ObjectId, OperationDefinition, OperationKind,
    SchemaSpec, Selection, TypeKind, TypeRef, WorldValue,
};
use crate::scalars;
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
    /// The field in the response that it is for.
    pub path: Path,
    /// `Type.field`.
    pub coordinate: String,
    /// The coerced arguments.
    pub arguments: JsonMap,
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
    /// The features that had a part in the response. See `coverage`.
    pub features: BTreeMap<&'static str, usize>,
}

/// The size of the largest response that is complete, in features. Nested lists of objects that refer to each other can
/// make one of many gigabytes, so a larger one is cut off, and only good for `Response::is_too_large`.
const LARGEST: usize = 20_000;

impl Response {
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
        None if scalars::VIADUCT.contains(&name) => "variable.custom_scalar",
        None => "variable.scalar",
    }
}

struct Reference<'a> {
    case: &'a Case,
    variables: JsonMap,
    response: Response,
}

/// Executes the request of the case.
pub fn execute(case: &Case) -> Response {
    let rejected = || {
        let errors = BTreeSet::from([(Path::default(), ErrorKind::Request)]);
        Response { errors, ..Response::default() }
    };
    let Some(operation) = case.operation.selected() else { return rejected() };
    let Ok(variables) = coerce_variable_values(&case.schema, &operation.variables, &case.variables) else {
        let mut response = rejected();
        response.features.insert("variable.rejected", 1);
        return response;
    };
    let mut reference = Reference { case, variables, response: Response::default() };
    reference.note_variables(operation);
    reference.execute_operation(operation);
    reference.response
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

    /// `ExecuteQuery` and `ExecuteMutation`. Fields of a mutation are executed one after another, which makes no
    /// difference here except for the order of the calls.
    fn execute_operation(&mut self, operation: &'a OperationDefinition) {
        let root = ObjectId::root(operation.kind.type_name());
        let sets = [(&operation.selections[..], false)];
        let root_fields = self.collect_fields(&root.type_name, &sets).len();
        self.saw_if(operation.kind == OperationKind::Mutation && root_fields > 1, "mutation.serial");
        let data = self.execute_selection_set(&root, &sets, &Path::default());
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
        let applies = self.case.schema.is_possible(on, object);
        self.saw(if applies { yes } else { no });
        self.saw_if(applies && on != object, "condition.on_abstract_type");
        applies
    }

    /// `ExecuteSelectionSet`
    fn execute_selection_set(&mut self, object: &ObjectId, sets: &[(&'a [Selection], bool)], path: &Path) -> Complete {
        let mut result = Ok(Map::new());
        if self.response.is_too_large() {
            return result.map(JsonValue::Object);
        }
        for (key, fields) in self.collect_fields(&object.type_name, sets) {
            let value = self.execute_field(object, &fields, &path.key(key));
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
    fn execute_field(&mut self, object: &ObjectId, fields: &[Collected<'a>], path: &Path) -> Complete {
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
        let (produced, timing) = if case.has_resolver(&object.type_name, &field.name) {
            let coordinate = format!("{}.{}", object.type_name, field.name);
            self.response.calls.push(Call { path: path.clone(), coordinate, arguments: arguments.clone() });
            self.saw("resolver");
            case.resolve(&object.type_name, &field.name, &arguments)
        } else {
            self.saw("data");
            case.read(object, &field.name)
        };
        self.saw_if(!timing.is_ready(), "timing.later");
        match produced {
            Produced::Failed(_) => {
                self.saw("failure");
                self.handle_field_error(&definition.ty, path, ErrorKind::Resolver)
            }
            Produced::Value(value) => self.complete_value(&definition.ty, &value, fields, path),
        }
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
    fn complete_value(&mut self, ty: &TypeRef, value: &WorldValue, fields: &[Collected<'a>], path: &Path) -> Complete {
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
                    let item = self.complete_value(item_type, item, fields, &path.index(index));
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
                let sets = fields.iter().map(|collected| (&collected.field.selections[..], collected.in_fragment));
                let completed = self.execute_selection_set(object, &sets.collect::<Vec<_>>(), path);
                self.saw_if(completed.is_err(), "propagation.from_field");
                completed
            }
            (TypeRef::Named(name), WorldValue::Scalar(value)) if !self.case.schema.is_composite(name) => {
                let converted = match self.case.schema.get(name) {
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
                self.saw_if(scalars::VIADUCT.contains(&name.as_str()), "result.custom_scalar");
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
