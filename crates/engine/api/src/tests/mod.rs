mod checker_test;
mod code_injector_test;
mod document_parser_test;
mod engine_data_reader_test;
mod engine_schema_test;
mod engine_value_test;
mod error_builder_test;
mod error_reporter_test;
mod execution_attribution_test;
mod execution_context_test;
mod execution_input_test;
mod execution_result_test;
mod executors_test;
mod fragment_test;
mod global_id_codec_default_test;
mod input_stream_source_test;
mod input_value_reader_test;
mod materialized_field_value_reader_test;
mod module_config_source_test;
mod required_selection_set_support_test;
mod required_selection_set_test;
mod resolved_engine_object_data_test;
mod resolver_error_builder_test;
mod resolver_error_test;
mod resolver_instrumentation_test;
mod schema_id_test;
mod selections_parser_test;
mod stubs;
mod tenant_module_injector_factory_test;
mod tenant_name_context_test;
mod variables_resolver_test;

use std::sync::Arc;

use apollo_compiler::ast::Selection;
use serde_json::Value;
use vd_shared_errors::throwable::{Throwable, ViaductException};
use vd_shared_graphql::default_schema_factory::{add_defaults, AddDefaults};
use vd_shared_graphql::graph_ql_schema::GraphQLSchema;
use vd_shared_graphql::source_location::SourceLocation;
use vd_shared_graphql::type_definition_registry::TypeDefinitionRegistry;

use crate::engine_object_data::{GraphQLObjectType, SyncEngineObjectData};
use crate::engine_schema::EngineSchema;
use crate::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::resolver_error::PathSegment;
use crate::JsonMap;

/// A schema with the default definitions, such as `Query` and the built-in directives.
fn schema(sdl: &str) -> EngineSchema {
    let mut registry = TypeDefinitionRegistry::parse(sdl, "test.graphqls").unwrap();
    add_defaults(&mut registry, AddDefaults { allow_existing: true, ..Default::default() }).unwrap();
    EngineSchema::new(GraphQLSchema::make_unexecutable_schema(registry).unwrap())
}

fn object_type(schema: &EngineSchema, name: &str) -> GraphQLObjectType {
    schema.schema().get_object(name).unwrap().clone()
}

/// The fields of `Query`, from a schema with only those.
fn query_type(fields: &str) -> GraphQLObjectType {
    object_type(&schema(&format!("extend type Query {{ {fields} }}")), "Query")
}

fn map(value: Value) -> JsonMap {
    match value {
        Value::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

/// An object of the given type whose values are scalars and lists.
fn object_data(object_type: &GraphQLObjectType, values: Value) -> Arc<dyn SyncEngineObjectData> {
    let mut builder = ResolvedEngineObjectData::builder(object_type.clone());
    for (selection, value) in map(values) {
        builder.put(selection, value);
    }
    builder.build()
}

/// The selections on one line.
fn compact(selections: &[Selection]) -> String {
    let printed: Vec<_> = selections.iter().map(|selection| selection.serialize().no_indent().to_string()).collect();
    printed.join(" ")
}

/// The failure, which must be of type `E`.
#[track_caller]
fn failure<E: ViaductException>(result: Result<impl Sized, impl Into<Throwable>>) -> Throwable {
    let Err(error) = result else { panic!("did not fail") };
    let error = error.into();
    assert!(error.is::<E>(), "{error:?}");
    error
}

fn location(line: i32, column: i32) -> SourceLocation {
    SourceLocation::new(line, column, None)
}

/// `response_path![ "user", 0 ]`
macro_rules! response_path {
    ($($segment:expr),*) => { vec![$(crate::resolver_error::PathSegment::from($segment)),*] };
}
use response_path;

#[test]
fn path_segments_convert_to_json_and_text() {
    let path = response_path!["users", 2, String::from("name")];
    let json: Vec<Value> = path.iter().map(Value::from).collect();
    assert_eq!(serde_json::json!(["users", 2, "name"]), Value::from(json));
    let text: Vec<String> = path.iter().map(PathSegment::to_string).collect();
    assert_eq!("users.2.name", text.join("."));
}
