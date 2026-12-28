//! How large a query is, with every fragment written out where it is spread.
use std::collections::HashMap;

use apollo_compiler::ast::Selection;
use apollo_compiler::Name;

use crate::parsed_selections::FragmentDefinitions;

/// The size of some selections. Too large numbers become `usize::MAX`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QuerySize {
    /// All fields.
    pub fields: usize,
    /// The fields of `fields` that ask about the schema: `__schema`, `__type`, and everything below them.
    pub introspection_fields: usize,
    /// The fragments with `@defer`, also if it is turned off.
    pub deferred_fragments: usize,
    /// How many fields are nested in each other.
    pub depth: usize,
}

/// Measures the selections of one document. Each fragment is only looked at once, so this takes no longer for ten
/// fragments that each spread the next one twice, which stand for a thousand fields.
pub struct Measure<'a> {
    fragments: &'a FragmentDefinitions,
    /// The fragments measured so far.
    known: HashMap<&'a Name, QuerySize>,
}
impl<'a> Measure<'a> {
    /// Measures selections that can spread these fragments.
    pub fn new(fragments: &'a FragmentDefinitions) -> Self {
        Self { fragments, known: HashMap::new() }
    }

    /// The size of these selections. A fragment that does not exist counts as empty.
    pub fn selections(&mut self, selections: &'a [Selection]) -> QuerySize {
        let mut size = QuerySize::default();
        for selection in selections {
            let part = match selection {
                Selection::Field(field) => {
                    let below = self.selections(&field.selection_set);
                    let fields = below.fields.saturating_add(1);
                    let introspection_fields =
                        if is_introspection(&field.name) { fields } else { below.introspection_fields };
                    QuerySize { fields, introspection_fields, depth: below.depth + 1, ..below }
                }
                Selection::InlineFragment(fragment) => self.selections(&fragment.selection_set),
                Selection::FragmentSpread(spread) => self.fragment(&spread.fragment_name),
            };
            let is_deferred = match selection {
                Selection::Field(_) => false,
                Selection::InlineFragment(fragment) => fragment.directives.has("defer"),
                Selection::FragmentSpread(spread) => spread.directives.has("defer"),
            };
            size.deferred_fragments =
                size.deferred_fragments.saturating_add(part.deferred_fragments).saturating_add(is_deferred.into());
            size.fields = size.fields.saturating_add(part.fields);
            size.introspection_fields = size.introspection_fields.saturating_add(part.introspection_fields);
            size.depth = size.depth.max(part.depth);
        }
        size
    }

    fn fragment(&mut self, name: &Name) -> QuerySize {
        if let Some(size) = self.known.get(name) {
            return *size;
        }
        let Some(fragment) = self.fragments.get(name) else { return QuerySize::default() };
        // A fragment that spreads itself is not valid. This keeps it from going on forever.
        self.known.insert(&fragment.name, QuerySize::default());
        let size = self.selections(&fragment.selection_set);
        self.known.insert(&fragment.name, size);
        size
    }
}

/// Whether this field of the query type asks about the schema.
pub fn is_introspection(field_name: &str) -> bool {
    matches!(field_name, "__schema" | "__type")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast_node::parse_document;

    #[test]
    fn fragments_count_where_they_are_spread() {
        let measure = |text: &str| {
            let document = parse_document(text).unwrap();
            let operation = document.definitions[0].as_operation_definition().unwrap();
            let size = Measure::new(&FragmentDefinitions::of_document(&document)).selections(&operation.selection_set);
            (size.fields, size.introspection_fields, size.depth)
        };
        assert_eq!((4, 0, 2), measure("{ a { b } ... { c { d } } }"));
        assert_eq!((5, 3, 4), measure("{ a { __schema { types { name } } } b }"));
        let doubling = |levels: usize| {
            let fragment = |i| format!("fragment F{i} on Query {{ a {{ ...F{0} }} b {{ ...F{0} }} }} ", i + 1);
            let fragments: String = (0..levels).map(fragment).collect();
            measure(&format!("{{ ...F0 }} {fragments} fragment F{levels} on Query {{ c }}"))
        };
        assert_eq!((2 + 4 + 8 + 8, 0, 4), doubling(3));
        assert_eq!((usize::MAX, 0, 101), doubling(100));
    }
}
