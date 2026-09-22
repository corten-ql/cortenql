// Ported from ModuleResolversTest.kt, ExecutionRegistryValidatorTest.kt and
// ExecutionRegistrySchemaValidatorTest.kt
use std::sync::Arc;

use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::exceptions::TenantModuleException;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_shared_bootstrap::execution_registry::{ExecutionRegistryConfigFile, FieldEntryConfig, NodeEntryConfig};
use vd_shared_errors::throwable::Throwable;

use super::{assert_contains, field_entry, node_entry, schema, TestResolver};
use crate::tenant_loading::module_resolvers::{
    filter_fields_by_schema, filter_nodes_by_schema, validate_schema_free, ModuleResolvers,
};
use crate::tests::failure;

const SCHEMA: &str = "type TestType { aField: String }
    interface TestInterface { id: ID! }
    type TestNode implements Node @resolver { id: ID! }
    extend type Query { testField: TestType }";

struct TestFactory;
impl ExecutorFactory for TestFactory {
    fn create_field_resolver_executor(
        &self,
        entry: &FieldEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn FieldResolverExecutor>, Throwable> {
        Ok(Arc::new(TestResolver::new(&entry.attribution)))
    }
    fn create_node_resolver_executor(
        &self,
        entry: &NodeEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn NodeResolverExecutor>, Throwable> {
        Ok(Arc::new(TestResolver::new(&entry.attribution)))
    }
}

fn config(fields: &[(&str, &str, &str)], nodes: &[(&str, &str)]) -> ExecutionRegistryConfigFile {
    ExecutionRegistryConfigFile {
        fields: fields.iter().map(|(type_name, field, class)| field_entry(type_name, field, class)).collect(),
        nodes: nodes.iter().map(|(type_name, class)| node_entry(type_name, class)).collect(),
        ..ExecutionRegistryConfigFile::new("TestFactory")
    }
}

#[test]
fn creates_executors_for_known_entries() {
    let fields = [("TestType", "aField", "A"), ("RemovedType", "field", "B"), ("RemovedType", "field", "C")];
    let nodes = [("TestNode", "A"), ("RemovedNode", "B"), ("RemovedNode", "C")];
    let module = ModuleResolvers::new(Arc::new(config(&fields, &nodes)), Arc::new(TestFactory));
    let schema = schema(SCHEMA);
    let fields = module.field_resolver_executors(&schema).unwrap();
    let [(coordinate, executor)] = &fields[..] else { panic!("{} executors", fields.len()) };
    assert_eq!(&("TestType".to_owned(), "aField".to_owned()), coordinate);
    assert_eq!("TestType.aField", executor.resolver_id());
    let nodes = module.node_resolver_executors(&schema).unwrap();
    let [(type_name, executor)] = &nodes[..] else { panic!("{} executors", nodes.len()) };
    assert_eq!(("TestNode", "TestNode"), (type_name.as_str(), executor.type_name()));
    assert_eq!("ModuleResolvers(tenant=null, api=null, executorFactory=TestFactory)", module.to_string());
}

#[test]
fn duplicates_of_known_entries_are_an_error() {
    let fields = [("TestType", "aField", "A"), ("TestType", "aField", "B")];
    let nodes = [("TestNode", "A"), ("TestNode", "B")];
    let module = ModuleResolvers::new(Arc::new(config(&fields, &nodes)), Arc::new(TestFactory));
    failure::<TenantModuleException>(module.field_resolver_executors(&schema(SCHEMA)));
    failure::<TenantModuleException>(module.node_resolver_executors(&schema(SCHEMA)));
}

#[test]
fn duplicates_without_a_schema() {
    let valid = config(&[("A", "x", "R"), ("A", "y", "R"), ("B", "x", "R")], &[("A", "R"), ("B", "R")]);
    validate_schema_free(&valid).unwrap();
    let fields = config(&[("Query", "a", "com.example.One"), ("Query", "a", "com.example.Other")], &[]);
    let error = failure::<TenantModuleException>(validate_schema_free(&fields));
    let expected = "Duplicate resolver for type Query and field a: com.example.One and com.example.Other both define";
    assert_contains(&error, &[expected]);
    let mut nodes = config(&[], &[("TestNode", "com.example.One"), ("TestNode", "com.example.Other")]);
    nodes.nodes[1].is_batching = true;
    let error = failure::<TenantModuleException>(validate_schema_free(&nodes));
    let expected = "Duplicate node resolver for type TestNode: com.example.One and com.example.Other both define";
    assert_contains(&error, &[expected]);
}

#[test]
fn filters_by_schema() {
    let fields = [
        ("TestType", "aField", ""),
        ("TestType", "missingField", ""),
        ("GhostType", "someField", ""),
        ("TestInterface", "id", ""),
    ];
    let nodes = [("TestNode", ""), ("GhostType", ""), ("TestInterface", ""), ("TestType", "")];
    let config = config(&fields, &nodes);
    assert_eq!(vec![&config.fields[0]], filter_fields_by_schema(&config.fields, &schema(SCHEMA)));
    assert_eq!(vec![&config.nodes[0]], filter_nodes_by_schema(&config.nodes, &schema(SCHEMA)));
}
