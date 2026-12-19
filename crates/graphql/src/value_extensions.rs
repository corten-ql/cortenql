//! Reading literal values and the variables they reference.
//!
//! [`raw_value`] turns a literal into JSON without looking at a schema type; `values_resolver` is the
//! counterpart that coerces against one. The `collect_variable_references` functions walk [`AstNode`]s to
//! find the variables a selection
//! set needs, with or without following fragment spreads.
use std::collections::HashSet;

use apollo_compiler::ast::Value;
use apollo_compiler::collections::IndexSet;
use apollo_compiler::Name;
use serde_json::{Map, Value as JsonValue};

use crate::ast_node::AstNode;
use crate::parsed_selections::{FragmentDefinitions, ParsedSelections};

/// The plain value of a literal, without regard to its type in the schema. Unset variables are null.
/// As upstream, integers wrap to 32 bits and floats are rounded to single precision.
pub fn raw_value(value: &Value, variables: &Map<String, JsonValue>) -> JsonValue {
    match value {
        Value::Null => JsonValue::Null,
        Value::Enum(name) => name.as_str().into(),
        Value::Variable(name) => variables.get(name.as_str()).cloned().unwrap_or_default(),
        Value::String(text) => text.as_str().into(),
        Value::Float(number) => number.as_str().parse::<f32>().unwrap_or_default().into(),
        Value::Int(number) => wrap_to_i32(number.as_str()).into(),
        Value::Boolean(value) => (*value).into(),
        Value::List(values) => values.iter().map(|value| raw_value(value, variables)).collect(),
        Value::Object(fields) => {
            fields.iter().map(|(name, value)| (name.to_string(), raw_value(value, variables))).collect()
        }
    }
}

/// Java: `BigInteger.intValue()`, the low 32 bits.
fn wrap_to_i32(digits: &str) -> i32 {
    let (negative, digits) = digits.strip_prefix('-').map_or((false, digits), |rest| (true, rest));
    let value = digits.bytes().fold(0i32, |n, digit| n.wrapping_mul(10).wrapping_add(i32::from(digit - b'0')));
    if negative {
        value.wrapping_neg()
    } else {
        value
    }
}

/// The variables referenced in this node, without following fragment spreads.
pub fn collect_variable_references<'a>(node: impl Into<AstNode<'a>>) -> IndexSet<Name> {
    collect_variable_references_following_fragments(node, &FragmentDefinitions::default())
}

/// The variables referenced in this node and the fragments it spreads.
pub fn collect_variable_references_following_fragments<'a>(
    node: impl Into<AstNode<'a>>,
    fragments: &FragmentDefinitions,
) -> IndexSet<Name> {
    fn visit<'a>(
        node: AstNode<'a>,
        fragments: &'a FragmentDefinitions,
        visited: &mut HashSet<&'a Name>,
        references: &mut IndexSet<Name>,
    ) {
        match node {
            AstNode::Value(value) => references.extend(value.as_variable().cloned()),
            AstNode::FragmentSpread(spread) if visited.insert(&spread.fragment_name) => {
                if let Some(fragment) = fragments.get(&spread.fragment_name) {
                    visit(AstNode::Fragment(fragment), fragments, visited, references);
                }
            }
            _ => {}
        }
        for child in node.children() {
            visit(child, fragments, visited, references);
        }
    }
    let mut references = IndexSet::default();
    visit(node.into(), fragments, &mut HashSet::new(), &mut references);
    references
}

impl ParsedSelections {
    /// The variables referenced in these selections and the fragments they spread.
    pub fn collect_variable_references(&self) -> IndexSet<Name> {
        collect_variable_references_following_fragments(&self.selections, &self.fragments)
    }
}
