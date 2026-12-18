//! Not compiled yet: the drafts in this folder that are not listed here. They test the parts that
//! are still drafts themselves.
mod cell_test;
mod arbitrary_conformance_test;
mod chained_resolver_instrumentation_test;
mod collect_fields_test;
mod constraints_test;
mod covers_test;
mod defer_usage_test;
mod engine_selection_set_factory_impl_test;
mod engine_selection_set_impl_extensions_oss_test;
mod engine_selection_set_impl_test;
mod exception_handler_test;
mod execution_selection_set_test;
mod execution_test;
mod execution_test_helpers;
mod field_completer_test;
mod incremental_delivery_test;
mod incremental_directive_validation_test;
mod index_test;
mod instrumented_engine_object_data_test;
mod key_tree_test;
mod ledger_reader_test;
mod legacy_input_interceptor_test;
pub(crate) mod mock_registry;
mod mat_helpers_test;
mod mat_ledger_impl_test;
mod mat_parameters_test;
mod node_engine_object_data_impl_test;
mod object_engine_result_test;
mod plan_filter_test;
mod polymorphic_key_tree_test;
mod projected_engine_selection_set_test;
mod query_plan_test;
mod request_scope_test;
mod returned_coverage_test;
mod sync_engine_object_data_factory_test;
mod sync_proxy_engine_object_data_test;
mod traversal_test;
mod value_test;
mod variable_inliner_test;
mod viaduct_execution_strategy_test;
mod work_graph_test;

use std::fmt;

use apollo_compiler::Name;
use serde_json::{json, Value as JsonValue};
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet};
use crate::api::selections_parser::parse_selections;
use crate::api::JsonMap;
use viaduct_errors::throwable::{Throwable, ViaductException};
use viaduct_graphql::default_schema_factory::{add_defaults, AddDefaults};
use viaduct_graphql::graph_ql_schema::GraphQLSchema;
use viaduct_graphql::type_definition_registry::TypeDefinitionRegistry;

use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::select::EngineSelectionSetImpl;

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

fn select(schema: &EngineSchema, type_name: &str, selections: &str, variables: JsonValue) -> EngineSelectionSetImpl {
    let parsed = parse_selections(type_name, selections).unwrap();
    EngineSelectionSetImpl::create(parsed, map(variables), schema.clone()).unwrap()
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
struct TestException;
impl fmt::Display for TestException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("test")
    }
}
impl std::error::Error for TestException {}
impl ViaductException for TestException {}

/// The failure, which must be of type `E`.
#[track_caller]
pub(crate) fn failure<E: ViaductException>(result: Result<impl Sized, Throwable>) -> Throwable {
    let Err(error) = result else { panic!("did not fail") };
    assert!(error.is::<E>(), "{error:?}");
    error
}

fn name(name: &str) -> Name {
    Name::new(name).unwrap()
}
fn key(field_name: &str) -> Key {
    key_with(field_name, None, json!({}))
}
fn key_with(field_name: &str, alias: Option<&str>, arguments: JsonValue) -> Key {
    Key::new(name(field_name), alias.map(name), map(arguments))
}
fn object_type(schema: &EngineSchema, type_name: &str) -> GraphQLObjectType {
    schema.schema().get_object(type_name).unwrap().clone()
}
