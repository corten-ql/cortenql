//! How much memory the arguments of an operation take, before any of them is made.
//!
//! Each field gets its own copy of its arguments. So a variable takes its memory once for each place that uses it, and
//! a list can use it thousands of times. A request of 130 KB could take 3 GB that way. The same goes for the default
//! values of input fields: `{}` is two characters, but the resolver gets every field that has a default.
use std::collections::HashMap;

use apollo_compiler::ast::{Argument, InputValueDefinition, Selection, Value, VariableDefinition};
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::{Name, Node};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use serde_json::Value as JsonValue;

use crate::api::engine_schema::EngineSchema;
use crate::api::JsonMap;

/// What a field of a JSON object takes besides the text of its name and its value: the name and its hash.
const ENTRY: usize = size_of::<String>() + size_of::<usize>();

/// Adds up the arguments of the selections of one document. Each fragment and each variable is only looked at once.
/// Too large numbers become `usize::MAX`.
pub(crate) struct ArgumentSize<'a> {
    schema: &'a EngineSchema,
    fragments: &'a FragmentDefinitions,
    /// The bytes that each variable takes.
    variables: HashMap<&'a str, usize>,
    /// The fragments measured so far.
    known: HashMap<&'a Name, usize>,
    /// The default values measured so far, by their address in the schema.
    defaults: HashMap<*const Value, usize>,
    /// The arguments that a field of a type can have, see [`Self::arguments`].
    arguments: HashMap<(&'a Name, &'a Name), Vec<&'a [Node<InputValueDefinition>]>>,
}
impl<'a> ArgumentSize<'a> {
    /// `variables` are the coerced values, with their default values.
    pub fn new(schema: &'a EngineSchema, fragments: &'a FragmentDefinitions, variables: &'a JsonMap) -> Self {
        let variables = variables.iter().map(|(name, value)| (name.as_str(), value_bytes(value))).collect();
        let (known, defaults, arguments) = Default::default();
        Self { schema, fragments, variables, known, defaults, arguments }
    }

    /// The bytes that the values of the variables will take, each of them once. They are measured as the client sent
    /// them, because coercing them adds the default values. What does not fit its type is refused there.
    pub fn sent_variables(&mut self, definitions: &'a [Node<VariableDefinition>], sent: &JsonMap) -> usize {
        sum(definitions.iter().map(|definition| {
            let type_name = definition.ty.inner_named_type();
            match (sent.get(definition.name.as_str()), &definition.default_value) {
                (Some(value), _) => self.sent(value, type_name),
                (None, Some(default)) => self.default(default, type_name),
                (None, None) => 0,
            }
        }))
    }
    fn sent(&mut self, value: &JsonValue, type_name: &'a Name) -> usize {
        let content = match (value, self.schema.schema().types.get(type_name)) {
            (JsonValue::Array(items), _) => sum(items.iter().map(|item| self.sent(item, type_name))),
            (JsonValue::Object(fields), Some(ExtendedType::InputObject(input))) => {
                sum(input.fields.values().map(|field| {
                    let type_name = field.ty.inner_named_type();
                    let value = match (fields.get(field.name.as_str()), &field.default_value) {
                        (Some(value), _) => self.sent(value, type_name),
                        (None, Some(default)) => self.default(default, type_name),
                        (None, None) => return 0,
                    };
                    sum([ENTRY, field.name.len(), value])
                }))
            }
            _ => return value_bytes(value),
        };
        sum([size_of::<JsonValue>(), content])
    }

    /// The bytes that the arguments of the fields take, with every fragment written out where it is spread. `on` is the
    /// type that the selections are on.
    pub fn selections(&mut self, on: &'a Name, selections: &'a [Selection]) -> usize {
        sum(selections.iter().map(|selection| match selection {
            Selection::Field(field) => {
                // `__typename` and the like have no arguments that matter.
                let Ok(definition) = self.schema.schema().type_field(on, &field.name) else { return 0 };
                // Which type the object has is not known yet, so the one that takes the most counts.
                let of_types = self.arguments(on, &field.name).into_iter();
                let own = of_types.map(|arguments| self.fields(arguments, |name| written(&field.arguments, name)));
                let own = own.max().unwrap_or_default();
                sum([own, self.selections(definition.ty.inner_named_type(), &field.selection_set)])
            }
            Selection::InlineFragment(fragment) => {
                self.selections(fragment.type_condition.as_ref().unwrap_or(on), &fragment.selection_set)
            }
            Selection::FragmentSpread(spread) => self.fragment(&spread.fragment_name),
        }))
    }

    /// The arguments of a field of this type and of the object types that it can be. A type can have other default values
    /// than its interface, and more arguments. Most have the same ones, which are only here once.
    fn arguments(&mut self, on: &'a Name, field: &'a Name) -> Vec<&'a [Node<InputValueDefinition>]> {
        let schema = self.schema;
        let find = || {
            let object_types = schema.rels().possible_object_types(on).into_iter().flat_map(|types| types.iter());
            let mut found: Vec<&[Node<InputValueDefinition>]> = Vec::new();
            for type_name in std::iter::once(on).chain(object_types) {
                let Ok(definition) = schema.schema().type_field(type_name, field) else { continue };
                let defaults = |arguments: &'a [Node<InputValueDefinition>]| {
                    arguments.iter().map(|argument| (&argument.name, &argument.default_value))
                };
                if !found.iter().any(|known| defaults(known).eq(defaults(&definition.arguments))) {
                    found.push(&definition.arguments);
                }
            }
            found
        };
        self.arguments.entry((on, field)).or_insert_with(find).clone()
    }

    fn fragment(&mut self, name: &Name) -> usize {
        if let Some(size) = self.known.get(name) {
            return *size;
        }
        let Some(fragment) = self.fragments.get(name) else { return 0 };
        // A fragment that spreads itself is not valid. This keeps it from going on forever.
        self.known.insert(&fragment.name, 0);
        let size = self.selections(&fragment.type_condition, &fragment.selection_set);
        self.known.insert(&fragment.name, size);
        size
    }

    /// The bytes of the arguments of a field, or of the fields of an input object. What is not written has its default.
    fn fields<'v>(
        &mut self,
        definitions: impl IntoIterator<Item = &'a Node<InputValueDefinition>>,
        written: impl Fn(&Name) -> Option<&'v Value>,
    ) -> usize {
        sum(definitions.into_iter().map(|definition| {
            let type_name = definition.ty.inner_named_type();
            // A variable that the client did not send leaves the default.
            let is_set =
                |value: &&Value| !matches!(value, Value::Variable(name) if !self.variables.contains_key(name.as_str()));
            let value = match (written(&definition.name).filter(is_set), &definition.default_value) {
                (Some(value), _) => self.value(value, type_name),
                (None, Some(default)) => self.default(default, type_name),
                (None, None) => return 0,
            };
            sum([ENTRY, definition.name.len(), value])
        }))
    }
    fn default(&mut self, default: &'a Node<Value>, type_name: &'a Name) -> usize {
        let address: *const Value = &**default;
        if let Some(size) = self.defaults.get(&address) {
            return *size;
        }
        // The schema has no default that leads back to itself.
        let size = self.value(default, type_name);
        self.defaults.insert(address, size);
        size
    }

    /// `type_name` is the type of the value, or of the items if it is a list.
    fn value(&mut self, value: &Value, type_name: &'a Name) -> usize {
        let content = match value {
            Value::Variable(name) => return self.variables.get(name.as_str()).copied().unwrap_or_default(),
            Value::String(text) => text.len(),
            Value::Int(number) => number.as_str().len(),
            Value::Float(number) => number.as_str().len(),
            Value::Enum(name) => name.len(),
            Value::List(items) => sum(items.iter().map(|item| self.value(item, type_name))),
            Value::Object(fields) => match self.schema.schema().types.get(type_name) {
                Some(ExtendedType::InputObject(input)) => self
                    .fields(input.fields.values().map(|field| &field.node), |name| {
                        fields.iter().find(|(field, _)| field == name).map(|(_, value)| &**value)
                    }),
                // Scalars such as `JSON` take any object.
                _ => sum(fields.iter().map(|(name, value)| sum([ENTRY, name.len(), self.value(value, type_name)]))),
            },
            Value::Null | Value::Boolean(_) => 0,
        };
        sum([size_of::<JsonValue>(), content])
    }
}

/// The value of an argument in the query.
fn written<'v>(arguments: &'v [Node<Argument>], name: &Name) -> Option<&'v Value> {
    arguments.iter().find(|argument| argument.name == *name).map(|argument| &*argument.value)
}

/// The bytes that the entries of a JSON object take.
pub(crate) fn json_bytes(fields: &JsonMap) -> usize {
    sum(fields.iter().map(|(name, value)| sum([ENTRY, name.len(), value_bytes(value)])))
}
fn value_bytes(value: &JsonValue) -> usize {
    let content = match value {
        JsonValue::String(text) => text.len(),
        JsonValue::Number(number) => number.as_str().len(),
        JsonValue::Array(items) => sum(items.iter().map(value_bytes)),
        JsonValue::Object(fields) => json_bytes(fields),
        JsonValue::Null | JsonValue::Bool(_) => 0,
    };
    sum([size_of::<JsonValue>(), content])
}

fn sum(sizes: impl IntoIterator<Item = usize>) -> usize {
    sizes.into_iter().fold(0, usize::saturating_add)
}
