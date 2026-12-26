//! How much memory the arguments of an operation take, before any of them is made.
//!
//! Each field gets its own copy of its arguments. So a variable takes its memory once for each place that uses it, and
//! a list can use it thousands of times. A request of 130 KB could take 3 GB that way. The same goes for the default
//! values of input fields: `{}` is two characters, but the resolver gets every field that has a default.
use std::collections::HashMap;

use apollo_compiler::ast::{Argument, InputValueDefinition, Selection, Value, VariableDefinition};
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::{Name, Node, Schema};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use serde_json::Value as JsonValue;

use crate::api::JsonMap;

/// What a field of a JSON object takes besides the text of its name and its value: the name and its hash.
const ENTRY: usize = size_of::<String>() + size_of::<usize>();

/// Adds up the arguments of the selections of one document. Each fragment and each variable is only looked at once.
/// Too large numbers become `usize::MAX`.
pub(crate) struct ArgumentSize<'a> {
    schema: &'a Schema,
    fragments: &'a FragmentDefinitions,
    /// The bytes that each variable takes.
    variables: HashMap<&'a str, usize>,
    /// The fragments measured so far.
    known: HashMap<&'a Name, usize>,
    /// The default values measured so far, by their address in the schema.
    defaults: HashMap<*const Value, usize>,
}
impl<'a> ArgumentSize<'a> {
    /// `variables` are the coerced values, with their default values.
    pub fn new(schema: &'a Schema, fragments: &'a FragmentDefinitions, variables: &'a JsonMap) -> Self {
        let variables = variables.iter().map(|(name, value)| (name.as_str(), value_bytes(value))).collect();
        Self { schema, fragments, variables, known: HashMap::new(), defaults: HashMap::new() }
    }

    /// The bytes that the values of the variables will take, each of them once. They are measured as the client sent
    /// them, because coercing them adds the default values. What does not fit its type is refused there.
    pub fn sent_variables(&mut self, definitions: &'a [Node<VariableDefinition>], sent: &JsonMap) -> usize {
        sum(definitions.iter().map(|definition| {
            let ty = definition.ty.inner_named_type();
            match (sent.get(definition.name.as_str()), &definition.default_value) {
                (Some(value), _) => self.sent(value, ty),
                (None, Some(default)) => self.default(default, ty),
                (None, None) => 0,
            }
        }))
    }
    fn sent(&mut self, value: &JsonValue, ty: &'a Name) -> usize {
        let content = match (value, self.schema.types.get(ty)) {
            (JsonValue::Array(items), _) => sum(items.iter().map(|item| self.sent(item, ty))),
            (JsonValue::Object(fields), Some(ExtendedType::InputObject(input))) => {
                sum(input.fields.values().map(|field| {
                    let ty = field.ty.inner_named_type();
                    let value = match (fields.get(field.name.as_str()), &field.default_value) {
                        (Some(value), _) => self.sent(value, ty),
                        (None, Some(default)) => self.default(default, ty),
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
                let Ok(definition) = self.schema.type_field(on, &field.name) else { return 0 };
                let own = self.fields(&definition.arguments, |name| written(&field.arguments, name));
                sum([own, self.selections(definition.ty.inner_named_type(), &field.selection_set)])
            }
            Selection::InlineFragment(fragment) => {
                self.selections(fragment.type_condition.as_ref().unwrap_or(on), &fragment.selection_set)
            }
            Selection::FragmentSpread(spread) => self.fragment(&spread.fragment_name),
        }))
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
            let ty = definition.ty.inner_named_type();
            // A variable that the client did not send leaves the default.
            let is_set =
                |value: &&Value| !matches!(value, Value::Variable(name) if !self.variables.contains_key(name.as_str()));
            let value = match (written(&definition.name).filter(is_set), &definition.default_value) {
                (Some(value), _) => self.value(value, ty),
                (None, Some(default)) => self.default(default, ty),
                (None, None) => return 0,
            };
            sum([ENTRY, definition.name.len(), value])
        }))
    }
    fn default(&mut self, default: &'a Node<Value>, ty: &'a Name) -> usize {
        let address: *const Value = &**default;
        if let Some(size) = self.defaults.get(&address) {
            return *size;
        }
        // The schema has no default that leads back to itself.
        let size = self.value(default, ty);
        self.defaults.insert(address, size);
        size
    }

    /// `ty` is the type of the value, or of the items if it is a list.
    fn value(&mut self, value: &Value, ty: &'a Name) -> usize {
        let content = match value {
            Value::Variable(name) => return self.variables.get(name.as_str()).copied().unwrap_or_default(),
            Value::String(text) => text.len(),
            Value::Int(number) => number.as_str().len(),
            Value::Float(number) => number.as_str().len(),
            Value::Enum(name) => name.len(),
            Value::List(items) => sum(items.iter().map(|item| self.value(item, ty))),
            Value::Object(fields) => match self.schema.types.get(ty) {
                Some(ExtendedType::InputObject(input)) => self
                    .fields(input.fields.values().map(|field| &field.node), |name| {
                        fields.iter().find(|(field, _)| field == name).map(|(_, value)| &**value)
                    }),
                // Scalars such as `JSON` take any object.
                _ => sum(fields.iter().map(|(name, value)| sum([ENTRY, name.len(), self.value(value, ty)]))),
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
