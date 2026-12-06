use super::schema;
use crate::api::engine_schema::{EngineSchema, FullSchema};

#[test]
fn schemas_compare_by_instance() {
    let schema_a = schema("extend type Query { name: String }");
    let schema_b = schema("extend type Query { name: String }");
    assert_eq!(schema_a, EngineSchema::new(schema_a.schema().clone()));
    assert_ne!(schema_a, schema_b);
}
#[test]
fn full_schema_reuses_type_relations() {
    let schema = schema("extend type Query { name: String }");
    let full = FullSchema::from(schema.clone());
    assert!(std::ptr::eq(schema.rels(), full.rels()));
    assert_eq!(schema, *full);
}
#[test]
fn mutation_namespaces() {
    let schema = schema(
        "extend type Query { namespace: QueryNamespace }
         type QueryNamespace @namespaceType { field: String }
         extend type Mutation { namespace: MutationNamespace result: MutationResult }
         type MutationNamespace @namespaceType { nested: NestedMutationNamespace }
         type NestedMutationNamespace @namespaceType { mutate: String parent: MutationNamespace }
         type MutationResult { id: ID behindResult: Unreachable }
         type Unreachable @namespaceType { x: Int }",
    );
    assert!(schema.is_mutation_namespace_type("MutationNamespace"));
    assert!(schema.is_mutation_namespace_type("NestedMutationNamespace"));
    assert!(!schema.is_mutation_namespace_type("QueryNamespace"));
    assert!(!schema.is_mutation_namespace_type("MutationResult"));
    assert!(!schema.is_mutation_namespace_type("Unreachable"));
}
#[test]
fn no_mutation_namespaces_without_a_mutation_type() {
    let schema =
        schema("extend type Query { namespace: QueryNamespace } type QueryNamespace @namespaceType { x: Int }");
    assert!(!schema.is_mutation_namespace_type("QueryNamespace"));
}
