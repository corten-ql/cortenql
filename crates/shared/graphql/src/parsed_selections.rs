use std::fmt;
use std::sync::Arc;

use apollo_compiler::ast::{Definition, Document, FragmentDefinition, InlineFragment, Selection};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::parser::{SourceMap, SourceSpan};
use apollo_compiler::{Name, Node};
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};

use crate::ast_node::AstNode;
use crate::selections_parser_utils::{find_entry_point_fragment, ENTRY_POINT_FRAGMENT_NAME};
use crate::source_location::SourceLocation;

/// Fragment definitions by name, with the sources needed to locate them.
#[derive(Debug, Clone, Default)]
pub struct FragmentDefinitions {
    by_name: IndexMap<Name, Node<FragmentDefinition>>,
    sources: SourceMap,
}

impl FragmentDefinitions {
    /// The fragments of a document. Its other definitions are ignored.
    pub fn of_document(document: &Document) -> Self {
        let fragments = document.definitions.iter().filter_map(Definition::as_fragment_definition);
        let by_name = fragments.map(|fragment| (fragment.name.clone(), fragment.clone())).collect();
        Self { by_name, sources: document.sources.clone() }
    }

    pub fn get(&self, name: &str) -> Option<&Node<FragmentDefinition>> {
        self.by_name.get(name)
    }

    pub fn names(&self) -> impl Iterator<Item = &Name> {
        self.by_name.keys()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Node<FragmentDefinition>> {
        self.by_name.values()
    }

    pub fn len(&self) -> usize {
        self.by_name.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }

    pub fn sources(&self) -> &SourceMap {
        &self.sources
    }

    /// Adds the fragments of `other`, replacing those with the same name.
    pub fn extend(&mut self, other: &Self) {
        self.by_name.extend(other.by_name.iter().map(|(name, fragment)| (name.clone(), fragment.clone())));
        add_sources(&mut self.sources, &other.sources);
    }

    pub fn source_location(&self, span: Option<SourceSpan>) -> Option<SourceLocation> {
        SourceLocation::from_span(span?, &self.sources)
    }
}

pub(crate) fn add_sources(sources: &mut SourceMap, more: &SourceMap) {
    Arc::make_mut(sources).extend(more.iter().map(|(id, file)| (*id, file.clone())));
}

/// A parsed representation of a GraphQL selections string.
#[derive(Debug, Clone)]
pub struct ParsedSelections {
    /// The type described by `selections`.
    pub type_name: String,
    /// Selections over `type_name`.
    pub selections: Vec<Selection>,
    /// The fragment definitions that `selections` may use, including the one they come from.
    pub fragments: FragmentDefinitions,
}

impl ParsedSelections {
    pub fn empty(type_name: impl Into<String>) -> Self {
        Self { type_name: type_name.into(), selections: Vec::new(), fragments: Default::default() }
    }

    pub fn from_document(type_name: &str, document: &Document) -> Result<Self, Throwable> {
        let mut seen = IndexSet::default();
        let mut repeated = IndexSet::default();
        for definition in &document.definitions {
            let fragment = definition.as_fragment_definition().ok_or_else(|| {
                IllegalArgumentException(format!(
                    "selections string may only contain fragment definitions. Found: {definition}"
                ))
            })?;
            if !seen.insert(&fragment.name) {
                repeated.insert(fragment.name.as_str());
            }
        }
        if !repeated.is_empty() {
            let names = repeated.into_iter().collect::<Vec<_>>().join(", ");
            return Err(IllegalArgumentException(format!(
                "Document contains repeated definitions for fragments with names: [{names}]"
            ))
            .into());
        }
        let fragments = FragmentDefinitions::of_document(document);
        let entry = find_entry_point_fragment(fragments.iter())?;
        if entry.type_condition != type_name {
            let message = format!("Fragment {} must be on type {type_name}", entry.name);
            return Err(IllegalArgumentException(message).into());
        }
        let selections = entry.selection_set.clone();
        Ok(Self { type_name: type_name.to_owned(), selections, fragments })
    }

    /// The fragment that `selections` were taken from, if it is among `fragments`.
    pub fn entry_fragment(&self) -> Option<&Node<FragmentDefinition>> {
        // Kotlin compares the selection sets by identity. Cloned selections still share their nodes.
        let same = |a: &Selection, b: &Selection| match (a, b) {
            (Selection::Field(a), Selection::Field(b)) => a.ptr_eq(b),
            (Selection::FragmentSpread(a), Selection::FragmentSpread(b)) => a.ptr_eq(b),
            (Selection::InlineFragment(a), Selection::InlineFragment(b)) => a.ptr_eq(b),
            _ => false,
        };
        self.fragments.iter().find(|fragment| {
            let other = &fragment.selection_set;
            !other.is_empty()
                && other.len() == self.selections.len()
                && other.iter().zip(&self.selections).all(|(a, b)| same(a, b))
        })
    }

    /// The entry fragment if there is one, and otherwise the bare selections.
    pub(crate) fn root(&self) -> AstNode<'_> {
        self.entry_fragment().map_or(AstNode::SelectionSet(&self.selections), AstNode::Fragment)
    }

    /// A document with every fragment in `fragments` and nothing else.
    pub fn to_document(&self) -> Document {
        let mut document = Document::new();
        document.sources = self.fragments.sources.clone();
        document.definitions = self.fragments.iter().cloned().map(Definition::FragmentDefinition).collect();
        document
    }

    /// Keeps only the selections along `path`, a list of response keys. Everything below the end of
    /// the path is kept. Returns `None` if nothing matches.
    ///
    /// The result may be structured differently, since fragment spreads are inlined, but it selects
    /// the same data as a filtered view of the original. For example, filtering `{a1, a2 {b1, b2}}`
    /// by `[a2, b1]` gives `{a2 {b1}}`, and by `[a2]` gives `{a2 {b1, b2}}`.
    ///
    /// Fails if a fragment is missing or, unlike upstream which overflows the stack, if fragments are cyclic.
    pub fn filter_to_path<S: AsRef<str>>(&self, path: &[S]) -> Result<Option<Self>, Throwable> {
        let path: Vec<&str> = path.iter().map(AsRef::as_ref).collect();
        let mut filter = PathFilter { fragments: &self.fragments, active: Vec::new() };
        let Some(selections) = filter.selections(&self.selections, &path)? else { return Ok(None) };
        let entry = Node::new(FragmentDefinition {
            name: ENTRY_POINT_FRAGMENT_NAME,
            type_condition: type_name(&self.type_name)?,
            directives: Default::default(),
            selection_set: selections.clone(),
        });
        let fragments = FragmentDefinitions {
            by_name: IndexMap::from_iter([(entry.name.clone(), entry)]),
            sources: self.fragments.sources.clone(),
        };
        Ok(Some(Self { type_name: self.type_name.clone(), selections, fragments }))
    }
}

pub(crate) fn type_name(name: &str) -> Result<Name, Throwable> {
    Name::new(name).map_err(|_| IllegalArgumentException(format!("Invalid type name: '{name}'")).into())
}

/// Compares the content, not the order of the fragments or where they were parsed from.
impl PartialEq for ParsedSelections {
    fn eq(&self, other: &Self) -> bool {
        self.type_name == other.type_name
            && self.selections == other.selections
            && self.fragments.by_name == other.fragments.by_name
    }
}
impl Eq for ParsedSelections {}

impl fmt::Display for ParsedSelections {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.to_document().fmt(f)
    }
}

struct PathFilter<'a> {
    fragments: &'a FragmentDefinitions,
    /// The fragments being inlined right now.
    active: Vec<&'a Name>,
}

impl<'a> PathFilter<'a> {
    fn selections(&mut self, selections: &'a [Selection], path: &[&str]) -> Result<Option<Vec<Selection>>, Throwable> {
        let mut kept = Vec::new();
        for selection in selections {
            kept.extend(self.selection(selection, path)?);
        }
        Ok((!kept.is_empty()).then_some(kept))
    }

    fn selection(&mut self, selection: &'a Selection, path: &[&str]) -> Result<Option<Selection>, Throwable> {
        Ok(match selection {
            Selection::Field(field) => {
                if path.first().is_some_and(|segment| field.response_name() != segment) {
                    return Ok(None);
                }
                if field.selection_set.is_empty() {
                    // With path left over, this field has no subtree that could match the rest of it.
                    return Ok((path.len() <= 1).then(|| selection.clone()));
                }
                let rest = path.get(1..).unwrap_or_default();
                self.selections(&field.selection_set, rest)?.map(|selections| {
                    let mut field = field.clone();
                    field.make_mut().selection_set = selections;
                    Selection::Field(field)
                })
            }
            Selection::InlineFragment(fragment) => {
                self.selections(&fragment.selection_set, path)?.map(|selections| {
                    let mut fragment = fragment.clone();
                    fragment.make_mut().selection_set = selections;
                    Selection::InlineFragment(fragment)
                })
            }
            Selection::FragmentSpread(spread) => {
                let name = &spread.fragment_name;
                let fragments = self.fragments;
                let fragment =
                    fragments.get(name).ok_or_else(|| IllegalStateException(format!("Missing fragment: {name}")))?;
                if self.active.contains(&name) {
                    return Err(IllegalStateException(format!("Fragment spreads itself: {name}")).into());
                }
                self.active.push(name);
                let selections = self.selections(&fragment.selection_set, path)?;
                self.active.pop();
                selections.map(|selection_set| {
                    Selection::InlineFragment(spread.same_location(InlineFragment {
                        type_condition: Some(fragment.type_condition.clone()),
                        directives: spread.directives.clone(),
                        selection_set,
                    }))
                })
            }
        })
    }
}
