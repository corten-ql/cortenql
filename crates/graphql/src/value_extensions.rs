//! Finds the variables that a node of a document refers to, with or without following fragment spreads.
use std::collections::HashSet;

use apollo_compiler::collections::IndexSet;
use apollo_compiler::Name;

use crate::ast_node::AstNode;
use crate::parsed_selections::{FragmentDefinitions, ParsedSelections};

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
