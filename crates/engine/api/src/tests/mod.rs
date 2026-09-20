//! Not compiled yet: the drafts in this folder that are not listed here. They are the execution
//! contracts and the mocks behind them, and the tests of the execution instrumentation. All of them
//! need `engine/runtime`.
mod checker_test;
mod document_parser_test;
mod engine_data_reader_test;
mod engine_schema_test;
mod engine_value_test;
mod execution_attribution_test;
mod execution_context_test;
mod execution_result_test;
mod executors_test;
mod fragment_test;
mod input_value_reader_test;
mod materialized_field_value_reader_test;
mod module_config_source_test;
mod required_selection_set_support_test;
mod required_selection_set_test;
mod resolved_engine_object_data_test;
mod resolver_instrumentation_test;
mod selections_parser_test;
mod stubs;
mod tenant_name_context_test;
mod variables_resolver_test;

use std::sync::Arc;

use apollo_compiler::ast::Selection;
use serde_json::Value;
use vd_shared_errors::throwable::{Throwable, ViaductException};
use vd_shared_graphql::default_schema_factory::{add_defaults, AddDefaults};
use vd_shared_graphql::graph_ql_schema::GraphQLSchema;
use vd_shared_graphql::type_definition_registry::TypeDefinitionRegistry;

use crate::engine_object_data::{GraphQLObjectType, SyncEngineObjectData};
use crate::engine_schema::EngineSchema;
use crate::resolved_engine_object_data::ResolvedEngineObjectData;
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
