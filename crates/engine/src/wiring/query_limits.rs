//! Refuses valid queries that ask for too much.
//!
//! A query of a kilobyte can ask for a response of gigabytes, because fragments and the lists of the schema multiply
//! each other. The size is known before anything is executed, so the queries are refused with the other errors of a
//! document.
use apollo_compiler::ast::{Definition, Document, Selection};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_graphql::query_size::{is_introspection, Measure};
use cortenql_graphql::validation::{ValidationError, ValidationErrorType, MAX_SELECTION_DEPTH};

/// How many fields of an operation can ask about the schema. The query of GraphiQL has less than 200.
const MAX_INTROSPECTION_FIELDS: usize = 500;

/// How many fragments of an operation can have `@defer`. Each one is a part of the response of its own, for each item of
/// a list.
const MAX_DEFERRED_FRAGMENTS: usize = 100;

/// What a query may ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryLimits {
    /// How many fields can be nested in each other.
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
    /// More than what clients normally ask for. The depth is the most that is possible.
    fn default() -> Self {
        Self {
            max_depth: MAX_SELECTION_DEPTH,
            max_fields: 10_000,
            max_argument_bytes: 32 * 1024 * 1024,
            allows_introspection: true,
        }
    }
}
impl QueryLimits {
    /// Why the first operation that is too large is refused. The document has to be valid.
    pub(crate) fn check(&self, document: &Document) -> Option<ValidationError> {
        let fragments = FragmentDefinitions::of_document(document);
        let mut measure = Measure::new(&fragments);
        for operation in document.definitions.iter().filter_map(Definition::as_operation_definition) {
            let size = measure.selections(&operation.selection_set);
            let (error_type, message) = if size.introspection_fields > 0 && !self.allows_introspection {
                (
                    ValidationErrorType::IntrospectionDisabled,
                    "Introspection has been disabled for this request".to_owned(),
                )
            } else if size.depth > self.max_depth {
                let message = format!("The query nests {} fields, and only {} are allowed", size.depth, self.max_depth);
                (ValidationErrorType::MaxQueryDepthExceeded, message)
            } else if size.fields > self.max_fields {
                let message = format!(
                    "The query selects {} fields, and only {} are allowed. A fragment counts wherever it is used",
                    size.fields, self.max_fields
                );
                (ValidationErrorType::MaxQueryFieldsExceeded, message)
            } else if size.introspection_fields > MAX_INTROSPECTION_FIELDS {
                let message = format!(
                    "The query selects {} fields about the schema, and only {MAX_INTROSPECTION_FIELDS} are allowed",
                    size.introspection_fields
                );
                (ValidationErrorType::BadFaithIntrospection, message)
            } else if size.deferred_fragments > MAX_DEFERRED_FRAGMENTS {
                let message = format!(
                    "The query defers {} fragments, and only {MAX_DEFERRED_FRAGMENTS} are allowed",
                    size.deferred_fragments
                );
                (ValidationErrorType::MaxQueryFieldsExceeded, message)
            } else {
                continue;
            };
            return Some(ValidationError::new(error_type, message));
        }
        document.definitions.iter().find_map(|definition| match definition {
            Definition::OperationDefinition(operation) => find_nested_lists(&operation.selection_set, &fragments, None),
            Definition::FragmentDefinition(fragment) => find_nested_lists(&fragment.selection_set, &fragments, None),
            _ => None,
        })
    }
}

/// How many of the long lists of the schema can be selected below each other, as in `types { fields { name } }`.
const MAX_NESTED_LISTS: usize = 2;

/// An error if one of the lists of the schema is selected below itself, as in `fields { type { fields { name } } }`, or
/// below too many others, as in `types { interfaces { possibleTypes { name } } }`.
///
/// Each level multiplies the size of the response by the number of types, or of fields that a type has. graphql-java
/// only has the first rule. `open` are the lists around the selections, or `None` outside of `__schema` and `__type`. Fragments are only
/// entered inside of them, where the number of fields is limited.
fn find_nested_lists<'a>(
    selections: &'a [Selection],
    fragments: &'a FragmentDefinitions,
    open: Option<&[&'a str]>,
) -> Option<ValidationError> {
    selections.iter().find_map(|selection| match selection {
        Selection::Field(field) => {
            let name = field.name.as_str();
            let is_list =
                matches!(name, "types" | "fields" | "inputFields" | "interfaces" | "possibleTypes" | "enumValues");
            match open {
                Some(open) if is_list && open.contains(&name) => {
                    let message = format!("A query about the schema cannot select '{name}' below '{name}'");
                    Some(ValidationError::new(ValidationErrorType::BadFaithIntrospection, message))
                }
                Some(open) if is_list && open.len() == MAX_NESTED_LISTS => {
                    let message = format!(
                        "A query about the schema cannot select '{name}' below '{}'. Ask for the parts in several queries",
                        open.join("' and '")
                    );
                    Some(ValidationError::new(ValidationErrorType::BadFaithIntrospection, message))
                }
                Some(open) if is_list => {
                    find_nested_lists(&field.selection_set, fragments, Some(&[open, &[name]].concat()))
                }
                None if is_introspection(name) => find_nested_lists(&field.selection_set, fragments, Some(&[])),
                open => find_nested_lists(&field.selection_set, fragments, open),
            }
        }
        Selection::InlineFragment(fragment) => find_nested_lists(&fragment.selection_set, fragments, open),
        Selection::FragmentSpread(spread) => {
            let fragment = open.and_then(|_| fragments.get(&spread.fragment_name))?;
            find_nested_lists(&fragment.selection_set, fragments, open)
        }
    })
}
