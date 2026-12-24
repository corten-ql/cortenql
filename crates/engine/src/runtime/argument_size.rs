//! How much memory the arguments of an operation take, before any of them is made.
//!
//! Each field gets its own copy of its arguments. So a variable takes its memory once for each place that uses it, and
//! a list can use it thousands of times. A request of 130 KB could take 3 GB that way.
use std::collections::HashMap;

use apollo_compiler::ast::{Argument, Selection, Value};
use apollo_compiler::{Name, Node};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use serde_json::Value as JsonValue;

use crate::api::JsonMap;

/// Adds up the arguments of the selections of one document. Each fragment and each variable is only looked at once.
/// Too large numbers become `usize::MAX`.
pub(crate) struct ArgumentSize<'a> {
    fragments: &'a FragmentDefinitions,
    /// The bytes that each variable takes.
    variables: HashMap<&'a str, usize>,
    /// The fragments measured so far.
    known: HashMap<&'a Name, usize>,
}
impl<'a> ArgumentSize<'a> {
    /// `variables` are the coerced values.
    pub fn new(fragments: &'a FragmentDefinitions, variables: &'a JsonMap) -> Self {
        let variables = variables.iter().map(|(name, value)| (name.as_str(), json_bytes(value))).collect();
        Self { fragments, variables, known: HashMap::new() }
    }

    /// The bytes that the arguments of all fields and directives take, with every fragment written out where it is
    /// spread.
    pub fn selections(&mut self, selections: &'a [Selection]) -> usize {
        sum(selections.iter().map(|selection| match selection {
            Selection::Field(field) => sum([self.arguments(&field.arguments), self.selections(&field.selection_set)]),
            Selection::InlineFragment(fragment) => self.selections(&fragment.selection_set),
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
        let size = self.selections(&fragment.selection_set);
        self.known.insert(&fragment.name, size);
        size
    }

    fn arguments(&self, arguments: &[Node<Argument>]) -> usize {
        sum(arguments.iter().map(|argument| self.value(&argument.value)))
    }

    fn value(&self, value: &Value) -> usize {
        let content = match value {
            Value::Variable(name) => return self.variables.get(name.as_str()).copied().unwrap_or_default(),
            Value::String(text) => text.len(),
            Value::Int(number) => number.as_str().len(),
            Value::Float(number) => number.as_str().len(),
            Value::Enum(name) => name.len(),
            Value::List(items) => sum(items.iter().map(|item| self.value(item))),
            Value::Object(fields) => sum(fields.iter().map(|(name, value)| sum([name.len(), self.value(value)]))),
            Value::Null | Value::Boolean(_) => 0,
        };
        sum([size_of::<JsonValue>(), content])
    }
}

fn json_bytes(value: &JsonValue) -> usize {
    let content = match value {
        JsonValue::String(text) => text.len(),
        JsonValue::Number(number) => number.as_str().len(),
        JsonValue::Array(items) => sum(items.iter().map(json_bytes)),
        JsonValue::Object(fields) => sum(fields.iter().map(|(name, value)| sum([name.len(), json_bytes(value)]))),
        JsonValue::Null | JsonValue::Bool(_) => 0,
    };
    sum([size_of::<JsonValue>(), content])
}

fn sum(sizes: impl IntoIterator<Item = usize>) -> usize {
    sizes.into_iter().fold(0, usize::saturating_add)
}
