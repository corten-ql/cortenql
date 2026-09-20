//! A uniform view of the nodes of an executable document, the counterpart of graphql-java's `Node`.
use std::fmt;

use apollo_compiler::ast::{
    Argument, Definition, Directive, Document, Field, FragmentDefinition, FragmentSpread, InlineFragment,
    OperationDefinition, Selection, Value, VariableDefinition,
};
use apollo_compiler::Node;
use vd_shared_errors::throwable::{Throwable, ViaductException};

/// A document that is not valid GraphQL syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidSyntaxException(pub String);
impl fmt::Display for InvalidSyntaxException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for InvalidSyntaxException {}
impl ViaductException for InvalidSyntaxException {}

/// Kotlin: `Parser.parse(text)`.
pub fn parse_document(text: &str) -> Result<Document, Throwable> {
    Document::parse(text, "document.graphql").map_err(|e| InvalidSyntaxException(e.errors.to_string()).into())
}

#[derive(Debug, Clone, Copy)]
pub enum AstNode<'a> {
    Document(&'a Document),
    Operation(&'a Node<OperationDefinition>),
    Fragment(&'a Node<FragmentDefinition>),
    VariableDefinition(&'a Node<VariableDefinition>),
    SelectionSet(&'a [Selection]),
    Field(&'a Node<Field>),
    FragmentSpread(&'a Node<FragmentSpread>),
    InlineFragment(&'a Node<InlineFragment>),
    Directive(&'a Node<Directive>),
    Argument(&'a Node<Argument>),
    Value(&'a Node<Value>),
}

impl<'a> AstNode<'a> {
    /// The direct children, in the order graphql-java visits them. References to types and
    /// the definitions of a schema are left out.
    pub fn children(self) -> Vec<AstNode<'a>> {
        fn selection_set(selections: &[Selection]) -> Option<AstNode<'_>> {
            (!selections.is_empty()).then_some(AstNode::SelectionSet(selections))
        }
        match self {
            Self::Document(document) => document
                .definitions
                .iter()
                .filter_map(|definition| match definition {
                    Definition::OperationDefinition(operation) => Some(Self::Operation(operation)),
                    Definition::FragmentDefinition(fragment) => Some(Self::Fragment(fragment)),
                    _ => None,
                })
                .collect(),
            Self::Operation(operation) => {
                let variables = operation.variables.iter().map(Self::VariableDefinition);
                let directives = operation.directives.iter().map(Self::Directive);
                variables.chain(directives).chain(selection_set(&operation.selection_set)).collect()
            }
            Self::Fragment(fragment) => {
                let directives = fragment.directives.iter().map(Self::Directive);
                directives.chain(selection_set(&fragment.selection_set)).collect()
            }
            Self::VariableDefinition(variable) => {
                let default_value = variable.default_value.iter().map(Self::Value);
                default_value.chain(variable.directives.iter().map(Self::Directive)).collect()
            }
            Self::SelectionSet(selections) => selections.iter().map(Self::from).collect(),
            Self::Field(field) => {
                let arguments = field.arguments.iter().map(Self::Argument);
                let directives = field.directives.iter().map(Self::Directive);
                arguments.chain(directives).chain(selection_set(&field.selection_set)).collect()
            }
            Self::FragmentSpread(spread) => spread.directives.iter().map(Self::Directive).collect(),
            Self::InlineFragment(fragment) => {
                let directives = fragment.directives.iter().map(Self::Directive);
                directives.chain(selection_set(&fragment.selection_set)).collect()
            }
            Self::Directive(directive) => directive.arguments.iter().map(Self::Argument).collect(),
            Self::Argument(argument) => vec![Self::Value(&argument.value)],
            Self::Value(value) => match &**value {
                Value::List(values) => values.iter().map(Self::Value).collect(),
                Value::Object(fields) => fields.iter().map(|(_, value)| Self::Value(value)).collect(),
                _ => Vec::new(),
            },
        }
    }

    /// Everything below this node, each child before its own children.
    /// Does not go through fragment spreads or variable references.
    ///
    /// Upstream lists all direct children before any grandchildren; nothing depends on that.
    pub fn all_children(self) -> Vec<AstNode<'a>> {
        fn add<'a>(node: AstNode<'a>, all: &mut Vec<AstNode<'a>>) {
            for child in node.children() {
                all.push(child);
                add(child, all);
            }
        }
        let mut all = Vec::new();
        add(self, &mut all);
        all
    }
}

impl<'a> From<&'a Selection> for AstNode<'a> {
    fn from(selection: &'a Selection) -> Self {
        match selection {
            Selection::Field(field) => Self::Field(field),
            Selection::FragmentSpread(spread) => Self::FragmentSpread(spread),
            Selection::InlineFragment(fragment) => Self::InlineFragment(fragment),
        }
    }
}

macro_rules! from_reference {
    ($($variant:ident($ty:ty),)*) => {
        $(impl<'a> From<&'a $ty> for AstNode<'a> {
            fn from(node: &'a $ty) -> Self {
                Self::$variant(node)
            }
        })*
    };
}
from_reference! {
    Document(Document),
    Operation(Node<OperationDefinition>),
    Fragment(Node<FragmentDefinition>),
    VariableDefinition(Node<VariableDefinition>),
    SelectionSet([Selection]),
    SelectionSet(Vec<Selection>),
    Field(Node<Field>),
    FragmentSpread(Node<FragmentSpread>),
    InlineFragment(Node<InlineFragment>),
    Directive(Node<Directive>),
    Argument(Node<Argument>),
    Value(Node<Value>),
}
