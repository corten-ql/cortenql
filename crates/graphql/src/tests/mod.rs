mod bit_vector_basic_tests;
mod bit_vector_correctness_test;
mod default_schema_factory_test;
mod graph_ql_type_relations_test;
mod ids_test;
mod masked_set_test;
mod parsed_selections_test;
mod scalars_test;
mod scope_schema_transformation_test;
mod scope_visitors_test;
mod scoped_schema_builder_test;
mod source_location_test;
mod transformations_visitor_test;
mod type_definition_registry_test;
mod value_extensions_test;
mod validation_test;
mod values_resolver_test;
mod viaduct_query_traverser_test;

// Still drafts, so not compiled yet: the helpers that the engine's tests check results with
// (assert_matches_test, execution_result_assertions, has_error_test, result_json_assertion(_test),
// result_stream_assertion(_test)).

use crate::default_schema_factory::{add_defaults, AddDefaults};
use crate::graph_ql_schema::{get_children_for_type, ChildKey, GraphQLSchema, SchemaChild};
use crate::type_definition_registry::TypeDefinitionRegistry;

fn registry(sdl: &str) -> TypeDefinitionRegistry {
    TypeDefinitionRegistry::parse(sdl, "test.graphqls").unwrap()
}

/// A schema of exactly these definitions.
fn schema(sdl: &str) -> GraphQLSchema {
    GraphQLSchema::parse(sdl, "test.graphqls").unwrap()
}

/// A schema of these definitions and the Viaduct defaults.
fn schema_with_defaults(sdl: &str) -> GraphQLSchema {
    let mut registry = registry(sdl);
    add_defaults(&mut registry, AddDefaults { allow_existing: true, ..Default::default() }).unwrap();
    GraphQLSchema::make_unexecutable_schema(registry).unwrap()
}

/// The members of a type of any kind, fields before interfaces.
fn member_names(schema: &GraphQLSchema, type_name: &str) -> Vec<String> {
    names(&get_children_for_type(&schema.types[type_name]).unwrap())
}

fn names(children: &[SchemaChild]) -> Vec<String> {
    children.iter().map(|c| c.name().to_string()).collect()
}

fn key_names(keys: &[ChildKey]) -> Vec<&str> {
    keys.iter().map(|k| k.name().as_str()).collect()
}

fn has_field(schema: &GraphQLSchema, type_name: &str, field: &str) -> bool {
    schema.get_object(type_name).unwrap().fields.contains_key(field)
}

fn interfaces(schema: &GraphQLSchema, type_name: &str) -> Vec<String> {
    schema.get_object(type_name).unwrap().implements_interfaces.iter().map(|i| i.to_string()).collect()
}
