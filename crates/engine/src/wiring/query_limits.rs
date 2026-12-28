//! Refuses queries that ask for too much.
//!
//! A query of a kilobyte can ask for a response of gigabytes, because fragments and the lists of the schema multiply
//! each other. The size is known before anything else is done with the query.
use apollo_compiler::ast::{Definition, Document, Selection};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_graphql::query_size::{is_introspection, Measure, MAX_LEVELS};
use cortenql_graphql::validation::{ValidationError, ValidationErrorType};

/// How many fields of an operation can ask about the schema. The query of GraphiQL has less than 200.
const MAX_INTROSPECTION_FIELDS: usize = 500;

/// How many fragments of an operation can have `@defer`. Each one is a part of the response of its own, for each item of
/// a list.
const MAX_DEFERRED_FRAGMENTS: usize = 100;

/// What a query may ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryLimits {
    /// How many fields can be nested in each other. Whatever the limit is, fields and fragments together can have at
    /// most [`MAX_LEVELS`].
    pub max_depth: usize,
    /// How many fields an operation can select, with every fragment written out where it is spread. The items of lists
    /// do not matter.
    pub max_fields: usize,
    /// How many bytes the arguments of an operation can take together. A variable counts wherever it is used. Whatever
    /// the limit is, they can take at most 1 MiB and 8 bytes for each byte that the client sent.
    pub max_argument_bytes: usize,
    /// Whether clients can ask about the schema. `__typename` is always allowed.
    pub allows_introspection: bool,
}
impl Default for QueryLimits {
    /// More than what clients normally ask for.
    fn default() -> Self {
        Self { max_depth: MAX_LEVELS, max_fields: 10_000, max_argument_bytes: 32 * 1024 * 1024, allows_introspection: true }
    }
}
impl QueryLimits {
    /// Why the document is refused, if it asks for too much. It does not have to be valid.
    pub(crate) fn check(&self, document: &Document) -> Option<ValidationError> {
        let fragments = FragmentDefinitions::of_document(document);
        let mut measure = Measure::new(&fragments);
        let mut operations = document.definitions.iter().filter_map(Definition::as_operation_definition);
        operations.find_map(|operation| {
            let size = measure.selections(&operation.selection_set);
            if size.levels > MAX_LEVELS || size.depth > self.max_depth {
                Some(ValidationError::too_deep())
            } else if size.fields > self.max_fields
                || size.introspection_fields > MAX_INTROSPECTION_FIELDS
                || size.deferred_fragments > MAX_DEFERRED_FRAGMENTS
            {
                Some(ValidationError::too_large())
            } else if size.introspection_fields > 0 && !self.allows_introspection {
                let message = "Introspection has been disabled for this request";
                Some(ValidationError::new(ValidationErrorType::IntrospectionDisabled, message))
            } else {
                None
            }
        })
    }
}

/// Whether the document selects one of the lists of the schema below itself or below too many others. The document has to
/// be valid.
pub(crate) fn has_nested_lists(document: &Document) -> bool {
    let fragments = FragmentDefinitions::of_document(document);
    document.definitions.iter().any(|definition| match definition {
        Definition::OperationDefinition(operation) => nests_lists(&operation.selection_set, &fragments, None),
        Definition::FragmentDefinition(fragment) => nests_lists(&fragment.selection_set, &fragments, None),
        _ => false,
    })
}

/// How many of the long lists of the schema can be selected below each other, as in `types { fields { name } }`.
const MAX_NESTED_LISTS: usize = 2;

/// Whether one of the lists of the schema is selected below itself, as in `fields { type { fields { name } } }`, or
/// below too many others, as in `types { interfaces { possibleTypes { name } } }`.
///
/// Each level multiplies the size of the response by the number of types, or of fields that a type has. graphql-java
/// only has the first rule. `open` are the lists around the selections, or `None` outside of `__schema` and `__type`. Fragments are only
/// entered inside of them, where the number of fields is limited.
fn nests_lists<'a>(selections: &'a [Selection], fragments: &'a FragmentDefinitions, open: Option<&[&'a str]>) -> bool {
    selections.iter().any(|selection| match selection {
        Selection::Field(field) => {
            let name = field.name.as_str();
            let is_list =
                matches!(name, "types" | "fields" | "inputFields" | "interfaces" | "possibleTypes" | "enumValues");
            match open {
                Some(open) if is_list => {
                    open.contains(&name)
                        || open.len() == MAX_NESTED_LISTS
                        || nests_lists(&field.selection_set, fragments, Some(&[open, &[name]].concat()))
                }
                None if is_introspection(name) => nests_lists(&field.selection_set, fragments, Some(&[])),
                open => nests_lists(&field.selection_set, fragments, open),
            }
        }
        Selection::InlineFragment(fragment) => nests_lists(&fragment.selection_set, fragments, open),
        Selection::FragmentSpread(spread) => {
            let fragment = open.and_then(|_| fragments.get(&spread.fragment_name));
            fragment.is_some_and(|fragment| nests_lists(&fragment.selection_set, fragments, open))
        }
    })
}
