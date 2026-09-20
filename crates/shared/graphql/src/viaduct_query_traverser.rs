//! Walks selections together with their schema types.
//!
//! Visits everything, including what `@skip` and `@include` would leave out. Fields are not merged, and
//! fragments are followed whatever their type condition. A fragment is followed once, however often it is
//! spread. Upstream copies graphql-java's `QueryTraverser`; only the parts Viaduct uses are here, so
//! there is no coercion of arguments and no support for stopping early.
use std::collections::HashSet;

use apollo_compiler::ast::{Field, FieldDefinition, FragmentDefinition, FragmentSpread, InlineFragment};
use apollo_compiler::{Name, Node, Schema};
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};

use crate::ast_node::AstNode;
use crate::parsed_selections::FragmentDefinitions;

/// A field and its place in the schema.
#[derive(Debug, Clone, Copy)]
pub struct FieldEnvironment<'a> {
    pub field: &'a Node<Field>,
    pub field_definition: &'a FieldDefinition,
    /// The type the field is selected on.
    pub parent_type: &'a Name,
    /// The field whose selections contain this one.
    pub parent: Option<&'a FieldEnvironment<'a>>,
}

impl FieldEnvironment<'_> {
    pub fn is_type_name_introspection_field(&self) -> bool {
        self.field.name == "__typename"
    }
}

/// `enter_*` is called before the children of a node, and `leave_*` after them.
#[allow(unused_variables)]
pub trait QueryVisitor {
    fn enter_field(&mut self, env: &FieldEnvironment) -> Result<(), Throwable> {
        Ok(())
    }
    fn leave_field(&mut self, env: &FieldEnvironment) -> Result<(), Throwable> {
        Ok(())
    }
    fn enter_inline_fragment(&mut self, fragment: &Node<InlineFragment>) -> Result<(), Throwable> {
        Ok(())
    }
    fn leave_inline_fragment(&mut self, fragment: &Node<InlineFragment>) -> Result<(), Throwable> {
        Ok(())
    }
    fn enter_fragment_spread(&mut self, spread: &Node<FragmentSpread>) -> Result<(), Throwable> {
        Ok(())
    }
    fn leave_fragment_spread(&mut self, spread: &Node<FragmentSpread>) -> Result<(), Throwable> {
        Ok(())
    }
    fn enter_fragment_definition(&mut self, fragment: &Node<FragmentDefinition>) -> Result<(), Throwable> {
        Ok(())
    }
    fn leave_fragment_definition(&mut self, fragment: &Node<FragmentDefinition>) -> Result<(), Throwable> {
        Ok(())
    }
}

/// Visits the selections in `root`, a document, operation, fragment definition, selection set or selection.
/// Unless a fragment says otherwise, they are selected on `parent_type`.
pub fn traverse_query<'a>(
    schema: &'a Schema,
    root: impl Into<AstNode<'a>>,
    parent_type: &str,
    fragments: &'a FragmentDefinitions,
    visitor: &mut dyn QueryVisitor,
) -> Result<(), Throwable> {
    let (parent_type, _) = schema
        .types
        .get_key_value(parent_type)
        .ok_or_else(|| IllegalArgumentException(format!("Unknown type: {parent_type}")))?;
    let mut traverser = Traverser { schema, fragments, visited_fragments: HashSet::new(), visitor };
    traverser.visit(root.into(), parent_type, None)
}

struct Traverser<'a, 'v> {
    schema: &'a Schema,
    fragments: &'a FragmentDefinitions,
    visited_fragments: HashSet<&'a Name>,
    visitor: &'v mut dyn QueryVisitor,
}

impl<'a> Traverser<'a, '_> {
    fn visit(
        &mut self,
        node: AstNode<'a>,
        parent_type: &'a Name,
        parent: Option<&FieldEnvironment>,
    ) -> Result<(), Throwable> {
        match node {
            AstNode::Document(_) | AstNode::Operation(_) | AstNode::SelectionSet(_) => {
                self.visit_children(node, parent_type, parent)
            }
            AstNode::Field(field) => {
                let definition = self.schema.type_field(parent_type, &field.name).map_err(|_| {
                    IllegalStateException(format!("Unknown field '{}' for type {parent_type}", field.name))
                })?;
                let env = FieldEnvironment { field, field_definition: definition, parent_type, parent };
                self.visitor.enter_field(&env)?;
                self.visit_children(node, definition.ty.inner_named_type(), Some(&env))?;
                self.visitor.leave_field(&env)
            }
            AstNode::InlineFragment(fragment) => {
                self.visitor.enter_inline_fragment(fragment)?;
                let parent_type = fragment.type_condition.as_ref().unwrap_or(parent_type);
                self.visit_children(node, parent_type, parent)?;
                self.visitor.leave_inline_fragment(fragment)
            }
            AstNode::FragmentSpread(spread) => {
                let name = &spread.fragment_name;
                let fragment = self
                    .fragments
                    .get(name)
                    .ok_or_else(|| IllegalStateException(format!("Missing fragment: {name}")))?;
                self.visitor.enter_fragment_spread(spread)?;
                self.visit(AstNode::Fragment(fragment), parent_type, parent)?;
                self.visitor.leave_fragment_spread(spread)
            }
            AstNode::Fragment(fragment) => {
                if !self.visited_fragments.insert(&fragment.name) {
                    return Ok(());
                }
                self.visitor.enter_fragment_definition(fragment)?;
                self.visit_children(node, &fragment.type_condition, parent)?;
                self.visitor.leave_fragment_definition(fragment)
            }
            // Arguments, directives and variables are not selections.
            _ => Ok(()),
        }
    }

    fn visit_children(
        &mut self,
        node: AstNode<'a>,
        parent_type: &'a Name,
        parent: Option<&FieldEnvironment>,
    ) -> Result<(), Throwable> {
        node.children().into_iter().try_for_each(|child| self.visit(child, parent_type, parent))
    }
}
