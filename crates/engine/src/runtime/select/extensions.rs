//! More operations on selection sets.
//!
//! These work on any `EngineSelectionSet`, through the trait only.
use apollo_compiler::ast::{Definition, Document, FragmentDefinition};
use apollo_compiler::collections::IndexSet;
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::selections_parser::ENTRY_POINT_FRAGMENT_NAME;
use cortenql_graphql::type_relations::GraphQLTypeRelation;

use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet};
use crate::hashing::sha256_hash;

#[cfg(test)]
use super::selection_set::{illegal, is_composite};

/// A SHA-256 hash of the selections as `print_as_field_set` gives them.
pub fn hash(selections: &dyn EngineSelectionSet) -> Result<String, Throwable> {
    Ok(sha256_hash(selections.print_as_field_set()?))
}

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

/// The coordinates of all selected fields, at any depth. Each is on an object type.
#[cfg(test)]
pub(crate) fn all_coords(
    selections: &dyn EngineSelectionSet,
    schema: &EngineSchema,
) -> Result<IndexSet<Coordinate>, Throwable> {
    let mut coordinates = IndexSet::default();
    visit_fields(selections, schema, &mut |object_type, field, _| {
        coordinates.insert((object_type.to_string(), field.to_owned()));
        Ok(())
    })?;
    Ok(coordinates)
}

/// The object types that can be reached through the selected fields, at any depth.
#[cfg(test)]
pub(crate) fn reachable_objects(
    selections: &dyn EngineSelectionSet,
    schema: &EngineSchema,
) -> Result<IndexSet<String>, Throwable> {
    let mut objects = IndexSet::default();
    visit_fields(selections, schema, &mut |_, _, nested| {
        if let Some(nested) = nested {
            let possible = schema.rels().possible_object_types(nested.type_name())?;
            objects.extend(possible.iter().map(|name| name.to_string()));
        }
        Ok(())
    })?;
    Ok(objects)
}

/// Gets the object type, the field name, and the selections below the field if its type has any.
#[cfg(test)]
type Visitor<'a> = dyn FnMut(&Name, &str, Option<&dyn EngineSelectionSet>) -> Result<(), Throwable> + 'a;

/// Calls `visit` with every object type and field, and with the selections below the field.
#[cfg(test)]
fn visit_fields(
    selections: &dyn EngineSelectionSet,
    schema: &EngineSchema,
    visit: &mut Visitor<'_>,
) -> Result<(), Throwable> {
    let scope = schema.rels().possible_object_types(selections.type_name())?;
    for selection in selections.selections() {
        let EngineSelection { type_condition, field_name, .. } = &selection;
        for object_type in schema.rels().possible_object_types(type_condition)?.intersect(scope).iter() {
            let definition = schema.schema().type_field(object_type, field_name);
            let definition =
                definition.map_err(|_| illegal(format!("Field {object_type}.{field_name} is not defined")))?;
            if !schema.schema().types.get(definition.ty.inner_named_type()).is_some_and(is_composite) {
                visit(object_type, field_name, None)?;
                continue;
            }
            let nested = selections.selection_set_for_field(object_type, field_name)?;
            visit(object_type, field_name, Some(&*nested))?;
            visit_fields(&*nested, schema, visit)?;
        }
    }
    Ok(())
}

/// The coordinate of the selected field: the type condition it was selected under and its name.
pub fn coord(selection: &EngineSelection) -> Coordinate {
    (selection.type_condition.clone(), selection.field_name.clone())
}

/// The coordinates of the selected fields, with the types they were selected on.
pub fn coordinates(selections: &dyn EngineSelectionSet) -> IndexSet<Coordinate> {
    selections.selections().iter().map(coord).collect()
}

/// How the type of the selection set is related to the type condition of a selection.
pub fn relation(
    selections: &dyn EngineSelectionSet,
    schema: &EngineSchema,
    selection: &EngineSelection,
) -> Result<GraphQLTypeRelation, Throwable> {
    schema.rels().relation(selections.type_name(), &selection.type_condition)
}
