// Ported from ModuleResolversTest.kt, ExecutionRegistryValidatorTest.kt and
// ExecutionRegistrySchemaValidatorTest.kt
use std::sync::Arc;

use super::{assert_contains, schema, TestResolver};
use crate::api::coordinate::Coordinate;
use crate::api::errors::ModuleError;
use crate::runtime::module_loading::module_resolvers::{
    is_known_field, is_known_node, ModuleResolvers, ResolverOfField, ResolverOfNode,
};
use crate::runtime::tests::failure;

const SCHEMA: &str = "type TestType { aField: String }
    interface TestInterface { id: ID! }
    type TestNode implements Node @resolver { id: ID! }
    extend type Query { testField: TestType }";

/// Fields as `(type, field, name)` and nodes as `(type, name)`, where the name is that of the resolver.
fn module(fields: &[(&str, &str, &str)], nodes: &[(&str, &str)]) -> ModuleResolvers {
    let module = fields.iter().fold(ModuleResolvers::new("test"), |module, (type_name, field_name, name)| {
        let resolver = Arc::new(TestResolver::new(name));
        module.with_field(*type_name, *field_name, Arc::new(move || Ok(resolver.clone() as _)))
    });
    nodes.iter().fold(module, |module, (type_name, name)| {
        let resolver = Arc::new(TestResolver { id: type_name.to_string(), ..TestResolver::new(name) });
        module.with_node(*type_name, Arc::new(move || Ok(resolver.clone() as _)))
    })
}

#[test]
fn creates_executors_for_known_entries() {
    let fields = [("TestType", "aField", "A"), ("RemovedType", "field", "B"), ("RemovedType", "field", "C")];
    let nodes = [("TestNode", "A"), ("RemovedNode", "B"), ("RemovedNode", "C")];
    let module = module(&fields, &nodes);
    let schema = schema(SCHEMA);
    let fields = module.field_resolver_executors(&schema).unwrap();
    let [ResolverOfField { coordinate, executor }] = &fields[..] else { panic!("{} executors", fields.len()) };
    assert_eq!(&Coordinate::new("TestType", "aField"), coordinate);
    assert_eq!("A", executor.resolver_id());
    let nodes = module.node_resolver_executors(&schema).unwrap();
    let [ResolverOfNode { type_name, executor }] = &nodes[..] else { panic!("{} executors", nodes.len()) };
    assert_eq!(("TestNode", "TestNode"), (type_name.as_str(), executor.type_name()));
    assert_eq!("module 'test'", module.to_string());
}

#[test]
fn duplicates_of_known_entries_are_an_error() {
    let fields = module(&[("TestType", "aField", "One"), ("TestType", "aField", "Other")], &[]);
    let error = failure::<ModuleError>(fields.field_resolver_executors(&schema(SCHEMA)));
    let expected = "Duplicate resolver for type TestType and field aField: One and Other both define this field.";
    assert_contains(&error, &[expected]);
    let nodes = module(&[], &[("TestNode", "One"), ("TestNode", "Other")]);
    let error = failure::<ModuleError>(nodes.node_resolver_executors(&schema(SCHEMA)));
    assert_contains(&error, &["Duplicate node resolver for type TestNode: One and Other both define this node."]);
    // Duplicates that the schema does not have are left out.
    let unknown = module(&[("Ghost", "a", "One"), ("Ghost", "a", "Other")], &[("Ghost", "One"), ("Ghost", "Other")]);
    assert!(unknown.field_resolver_executors(&schema(SCHEMA)).unwrap().is_empty());
    assert!(unknown.node_resolver_executors(&schema(SCHEMA)).unwrap().is_empty());
}

#[test]
fn filters_by_schema() {
    let schema = schema(SCHEMA);
    let fields =
        [("TestType", "aField"), ("TestType", "missingField"), ("GhostType", "someField"), ("TestInterface", "id")];
    let known = fields.map(|(type_name, field_name)| is_known_field(&schema, &Coordinate::new(type_name, field_name)));
    assert_eq!([true, false, false, false], known);
    let nodes = ["TestNode", "GhostType", "TestInterface", "TestType"];
    let nodes = nodes.map(|type_name| is_known_node(&schema, type_name));
    assert_eq!([true, false, false, false], nodes);
}
