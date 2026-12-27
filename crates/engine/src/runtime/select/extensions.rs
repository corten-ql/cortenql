//! More operations on selection sets.
//!
//! These work on any `EngineSelectionSet`, through the trait only.
use apollo_compiler::ast::{Definition, Document, Field, FragmentDefinition};
use apollo_compiler::{name, Name, Node};
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::selections_parser::ENTRY_POINT_FRAGMENT_NAME;
use cortenql_graphql::type_relations::GraphQLTypeRelation;

use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet};

/// The selections as a document with the fragment `Main`, or an empty document if there are none.
pub fn to_document(selections: &dyn EngineSelectionSet) -> Result<Document, Throwable> {
    let mut document = Document::new();
    if !selections.is_empty() {
        let fragment = to_fragment_definition(selections, ENTRY_POINT_FRAGMENT_NAME)?;
        document.definitions.push(Definition::FragmentDefinition(Node::new(fragment)));
    }
    Ok(document)
}

/// The selections as a fragment. The fragments it spreads become inline fragments.
pub fn to_fragment_definition(
    selections: &dyn EngineSelectionSet,
    name: Name,
) -> Result<FragmentDefinition, Throwable> {
    Ok(FragmentDefinition {
        name,
        type_condition: Name::new(selections.type_name()).map_err(Throwable::from_error)?,
        directives: Default::default(),
        selection_set: selections.to_selection_set()?,
    })
}

/// How the type of the selection set is related to the type condition of a selection.
pub fn relation(
    selections: &dyn EngineSelectionSet,
    schema: &EngineSchema,
    selection: &EngineSelection,
) -> Result<GraphQLTypeRelation, Throwable> {
    schema.rels().relation(selections.type_name(), &selection.type_condition)
}

/// The syntax of a `__typename` field, for selections that would be empty otherwise.
pub(crate) fn typename_syntax() -> Node<Field> {
    Node::new(Field {
        alias: None,
        name: name!("__typename"),
        arguments: Vec::new(),
        directives: Default::default(),
        selection_set: Vec::new(),
    })
}
