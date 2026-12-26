//! A uniform view of the nodes of an executable document, the counterpart of graphql-java's `Node`.
//!
//! `apollo-compiler` has a separate type for each kind of node. [`AstNode`] wraps a reference to any of them
//! so that generic walks can be written once: `defer_usage` and `value_extensions` use it to search a document
//! for directives and variable references. [`parse_document`] is the entry point for parsing an executable
//! document from text.
use std::fmt;

use apollo_compiler::ast::{
    Argument, Definition, Directive, Document, Field, FragmentDefinition, FragmentSpread, InlineFragment,
    OperationDefinition, Selection, Value, VariableDefinition,
};
use apollo_compiler::validation::DiagnosticList;
use apollo_compiler::Node;
use cortenql_errors::throwable::{CortenQLException, Throwable};

/// A document that is not valid GraphQL syntax.
///
/// The string holds the parser's diagnostics, and is what `Display` prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidSyntaxException(pub String);
impl fmt::Display for InvalidSyntaxException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for InvalidSyntaxException {}
impl CortenQLException for InvalidSyntaxException {}

/// Parses `text` as a GraphQL document, without validating it against a schema.
///
/// The source is named `document.graphql` in locations. Fails with a [`syntax_error`] when the text does not parse.
pub fn parse_document(text: &str) -> Result<Document, Throwable> {
    Document::parse(text, "document.graphql").map_err(|failure| syntax_error(&failure.errors))
}
/// An [`InvalidSyntaxException`] with the first error. Each one shows the text around it, so all errors of a text of
/// 20 KB together can have hundreds of megabytes.
pub fn syntax_error(errors: &DiagnosticList) -> Throwable {
    let first = errors.iter().next().map(|error| error.to_string());
    InvalidSyntaxException(first.unwrap_or_default()).into()
}

/// A borrowed node of an executable document, of any kind.
///
/// It is `Copy`, and converts from a reference to each of the wrapped types with `From`.
#[derive(Debug, Clone, Copy)]
pub enum AstNode<'a> {
    /// A whole document. Its children are its operations and fragment definitions only.
    Document(&'a Document),
    /// A query, mutation or subscription.
    Operation(&'a Node<OperationDefinition>),
    /// A named fragment definition.
    Fragment(&'a Node<FragmentDefinition>),
    /// A variable declared by an operation.
    VariableDefinition(&'a Node<VariableDefinition>),
    /// The selections between one pair of braces. Never empty when produced by [`AstNode::children`].
    SelectionSet(&'a [Selection]),
    /// A field selection.
    Field(&'a Node<Field>),
    /// A `...Name` spread. It has no link to the fragment it names, so walks do not enter that fragment.
    FragmentSpread(&'a Node<FragmentSpread>),
    /// An inline fragment, with or without a type condition.
    InlineFragment(&'a Node<InlineFragment>),
    /// A directive applied to another node.
    Directive(&'a Node<Directive>),
    /// An argument of a field or directive.
    Argument(&'a Node<Argument>),
    /// A literal value or variable reference. Lists and input objects have their elements as children.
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

/// Implements `From<&T>` for [`AstNode`] for each listed variant and the type it wraps.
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
