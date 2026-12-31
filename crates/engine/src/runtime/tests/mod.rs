mod constraints_test;
mod create_selections_test;
mod incremental_directive_validation_test;
pub(crate) mod mock_registry;
mod owned_selections_test;
mod projected_engine_selection_set_test;
mod request_scope_test;
mod selection_set_extensions_test;
mod selection_set_test;
mod value_test;
mod variable_inliner_test;
mod work_graph_test;

use std::any::Any;
use std::fmt;

use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet};
use crate::api::selections_parser::parse_selections;
use crate::api::JsonMap;
use cortenql_errors::error::Error;
use cortenql_graphql::default_schema_factory::{add_defaults, AddDefaults};
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::type_definition_registry::TypeDefinitionRegistry;
use serde_json::Value as JsonValue;

use crate::runtime::select::ParsedSelectionSet;

/// A schema with the default definitions, such as `Query`, `Node` and the built-in directives.
pub(crate) fn schema(sdl: &str) -> EngineSchema {
    let mut registry = TypeDefinitionRegistry::parse(sdl, "test.graphqls").unwrap();
    add_defaults(&mut registry, AddDefaults { allow_existing: true, ..Default::default() }).unwrap();
    EngineSchema::new(GraphQLSchema::make_unexecutable_schema(registry).unwrap())
}

/// A schema with only these definitions.
pub(crate) fn plain_schema(sdl: &str) -> EngineSchema {
    EngineSchema::new(GraphQLSchema::parse(sdl, "test.graphqls").unwrap())
}

pub(crate) fn map(value: JsonValue) -> JsonMap {
    match value {
        JsonValue::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

fn select(schema: &EngineSchema, type_name: &str, selections: &str, variables: JsonValue) -> ParsedSelectionSet {
    let parsed = parse_selections(type_name, selections).unwrap();
    ParsedSelectionSet::create(parsed, map(variables), schema.clone()).unwrap()
}

fn selection(type_condition: &str, field_name: &str, selection_name: &str) -> EngineSelection {
    EngineSelection {
        type_condition: type_condition.into(),
        field_name: field_name.into(),
        selection_name: selection_name.into(),
    }
}

/// The sorted names of the fields that are selected for every value of the selection set's type.
fn type_fields(selections: &dyn EngineSelectionSet) -> Vec<String> {
    let all = selections.selections().into_iter().map(|selection| selection.field_name);
    let mut fields: Vec<_> =
        all.filter(|field| selections.contains_field(selections.type_name(), field).unwrap()).collect();
    fields.sort();
    fields.dedup();
    fields
}

#[derive(Debug)]
struct TestError;
impl fmt::Display for TestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("test")
    }
}
impl std::error::Error for TestError {}

/// The failure, which must be of type `E`.
#[track_caller]
pub(crate) fn failure<E: Any>(result: Result<impl Sized, Error>) -> Error {
    let Err(error) = result else { panic!("did not fail") };
    assert!(error.is::<E>(), "{error:?}");
    error
}
