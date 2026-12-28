//! How large a query is, with every fragment written out where it is spread.
use std::collections::HashMap;

use apollo_compiler::ast::{DirectiveList, Selection};
use apollo_compiler::Name;

use crate::parsed_selections::FragmentDefinitions;

/// How many levels a document can have, where each pair of braces is one, also that of a fragment.
///
/// Upstream has no limit. On the JVM a query that is too deep fails with a `StackOverflowError`, but
/// here it would end the process. Queries of real clients nest less than 50.
pub const MAX_LEVELS: usize = 250;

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
    /// How many pairs of braces are within each other. `usize::MAX` if there are more than [`MAX_LEVELS`], and then the
    /// other numbers are too small.
    pub levels: usize,
}
impl QuerySize {
    const TOO_DEEP: Self =
        Self { fields: 0, introspection_fields: 0, deferred_fragments: 0, depth: 0, levels: usize::MAX };

    /// Of selections next to each other.
    fn and(self, other: Self) -> Self {
        Self {
            fields: self.fields.saturating_add(other.fields),
            introspection_fields: self.introspection_fields.saturating_add(other.introspection_fields),
            deferred_fragments: self.deferred_fragments.saturating_add(other.deferred_fragments),
            depth: self.depth.max(other.depth),
            levels: self.levels.max(other.levels),
        }
    }
}

/// Measures the selections of one document, which does not have to be valid. Each fragment is only looked at once, so
/// this takes no longer for ten fragments that each spread the next one twice, which stand for a thousand fields.
pub struct Measure<'a> {
    fragments: &'a FragmentDefinitions,
    /// The fragments measured so far. `None` while a fragment is being measured.
    known: HashMap<&'a Name, Option<QuerySize>>,
    /// Whether a fragment was found that spreads itself.
    has_circle: bool,
}
impl<'a> Measure<'a> {
    /// Measures selections that can spread these fragments.
    pub fn new(fragments: &'a FragmentDefinitions) -> Self {
        Self { fragments, known: HashMap::new(), has_circle: false }
    }

    /// The size of these selections. A fragment that does not exist counts as empty.
    pub fn selections(&mut self, selections: &'a [Selection]) -> QuerySize {
        let mut size = self.within(selections, MAX_LEVELS);
        // A circle has no depth of its own. No path through it is longer than all fragments together.
        if self.has_circle {
            let none = FragmentDefinitions::default();
            let own = |selections| Measure::new(&none).within(selections, MAX_LEVELS).levels;
            let all = self.fragments.iter().map(|fragment| own(&fragment.selection_set));
            size.levels = all.fold(own(selections), usize::saturating_add);
        }
        if size.levels > MAX_LEVELS {
            size.levels = usize::MAX;
        }
        size
    }

    /// The size of selections that can have so many `levels`. It stops there, so that it cannot overflow the stack.
    fn within(&mut self, selections: &'a [Selection], levels: usize) -> QuerySize {
        if levels == 0 {
            return QuerySize::TOO_DEEP;
        }
        let mut size = QuerySize::default();
        for selection in selections {
            size = size.and(match selection {
                Selection::Field(field) => {
                    let is_leaf = field.selection_set.is_empty();
                    let below =
                        if is_leaf { QuerySize::default() } else { self.within(&field.selection_set, levels - 1) };
                    let fields = below.fields.saturating_add(1);
                    let introspection_fields =
                        if is_introspection(&field.name) { fields } else { below.introspection_fields };
                    QuerySize { fields, introspection_fields, depth: below.depth + 1, ..below }
                }
                Selection::InlineFragment(fragment) => {
                    deferred(&fragment.directives).and(self.within(&fragment.selection_set, levels - 1))
                }
                Selection::FragmentSpread(spread) => {
                    deferred(&spread.directives).and(self.fragment(&spread.fragment_name, levels - 1))
                }
            });
        }
        size.levels = size.levels.saturating_add(1);
        size
    }

    fn fragment(&mut self, name: &Name, levels: usize) -> QuerySize {
        match self.known.get(name) {
            Some(Some(size)) => return *size,
            Some(None) => {
                self.has_circle = true;
                return QuerySize::default();
            }
            None => {}
        }
        let Some(fragment) = self.fragments.get(name) else { return QuerySize::default() };
        self.known.insert(&fragment.name, None);
        let size = self.within(&fragment.selection_set, levels);
        self.known.insert(&fragment.name, Some(size));
        size
    }
}

/// The size of a fragment with these directives, without what is in it.
fn deferred(directives: &DirectiveList) -> QuerySize {
    QuerySize { deferred_fragments: directives.has("defer").into(), ..QuerySize::default() }
}

/// Whether this field of the query type asks about the schema.
pub fn is_introspection(field_name: &str) -> bool {
    matches!(field_name, "__schema" | "__type")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast_node::parse_document;

    fn measure(text: &str) -> QuerySize {
        let document = parse_document(text).unwrap();
        let operation = document.definitions[0].as_operation_definition().unwrap();
        Measure::new(&FragmentDefinitions::of_document(&document)).selections(&operation.selection_set)
    }

    #[test]
    fn fragments_count_where_they_are_spread() {
        let measure = |text: &str| {
            let size = measure(text);
            (size.fields, size.introspection_fields, size.depth, size.levels)
        };
        assert_eq!((4, 0, 2, 3), measure("{ a { b } ... { c { d } } }"));
        assert_eq!((5, 3, 4, 4), measure("{ a { __schema { types { name } } } b }"));
        let doubling = |levels: usize| {
            let fragment = |i| format!("fragment F{i} on Query {{ a {{ ...F{0} }} b {{ ...F{0} }} }} ", i + 1);
            let fragments: String = (0..levels).map(fragment).collect();
            measure(&format!("{{ ...F0 }} {fragments} fragment F{levels} on Query {{ c }}"))
        };
        assert_eq!((2 + 4 + 8 + 8, 0, 4, 8), doubling(3));
        assert_eq!((usize::MAX, 0, 101, 202), doubling(100));
    }

    /// Without the limit, these would overflow the stack.
    #[test]
    fn fragments_in_a_long_row_or_circle_are_too_deep() {
        let row = |length: usize, last: &str| {
            let fragment = |i| format!("fragment F{i} on Query {{ ...F{} }} ", i + 1);
            let fragments: String = (0..length).map(fragment).collect();
            measure(&format!("{{ ...F0 }} {fragments} fragment F{length} on Query {{ {last} }}")).levels
        };
        assert_eq!(MAX_LEVELS, row(MAX_LEVELS - 2, "a"));
        assert_eq!(usize::MAX, row(MAX_LEVELS - 1, "a"));
        assert_eq!(usize::MAX, row(10_000, "a"));
        assert_eq!(MAX_LEVELS, row(MAX_LEVELS - 2, "...F0"));
        assert_eq!(usize::MAX, row(MAX_LEVELS - 1, "...F0"));
    }
}
