use std::collections::HashSet;
use std::fmt;

use apollo_compiler::Name;

use crate::ast_node::AstNode;
use crate::parsed_selections::{FragmentDefinitions, ParsedSelections};
use crate::source_location::SourceLocation;

/// An `@defer` directive and where it appeared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeferUsage {
    pub fragment_name: Option<Name>,
    pub source_location: Option<SourceLocation>,
}

impl fmt::Display for DeferUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@defer")?;
        if let Some(name) = &self.fragment_name {
            write!(f, " in fragment '{name}'")?;
        }
        if let Some(location) = &self.source_location {
            write!(f, " at {}:{}", location.line, location.column)?;
        }
        Ok(())
    }
}

impl ParsedSelections {
    /// The `@defer` usages in these selections and the fragments they reference.
    pub fn find_defer_usages(&self) -> Vec<DeferUsage> {
        find_defer_usages(self.root(), &self.fragments)
    }
}

/// The `@defer` usages in `root`, following fragment spreads. Each fragment is checked once.
/// Also reports `@defer(if: false)`, and `@defer` in selections with `@skip(if: true)`.
pub fn find_defer_usages<'a>(root: impl Into<AstNode<'a>>, fragments: &'a FragmentDefinitions) -> Vec<DeferUsage> {
    let mut finder = Finder { fragments, visited: HashSet::new(), usages: Vec::new() };
    finder.visit(root.into(), None);
    finder.usages
}

struct Finder<'a> {
    fragments: &'a FragmentDefinitions,
    visited: HashSet<&'a Name>,
    usages: Vec<DeferUsage>,
}

impl<'a> Finder<'a> {
    fn visit(&mut self, node: AstNode<'a>, mut fragment_name: Option<&'a Name>) {
        match node {
            AstNode::Fragment(fragment) => {
                if !self.visited.insert(&fragment.name) {
                    return;
                }
                fragment_name = Some(&fragment.name);
            }
            AstNode::Directive(directive) if directive.name == "defer" => self.usages.push(DeferUsage {
                fragment_name: fragment_name.cloned(),
                source_location: self.fragments.source_location(directive.location()),
            }),
            AstNode::FragmentSpread(spread) => {
                if let Some(fragment) = self.fragments.get(&spread.fragment_name) {
                    self.visit(AstNode::Fragment(fragment), fragment_name);
                }
            }
            _ => {}
        }
        for child in node.children() {
            self.visit(child, fragment_name);
        }
    }
}
