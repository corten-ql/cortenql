// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/EngineSchemaTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::schema_factory::SchemaFactory;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 17
pub struct EngineSchemaTest {

}

impl EngineSchemaTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn full_schema_reuses_type_relations_and_copying_produces_a_plain_engine_schema(&self) {
        let schema = mk_schema("extend type Query { name: String }".to_owned());
        let full_schema = FullSchema::new(schema);
        assert_same(schema.rels, full_schema.rels);
        assert_eq!(schema.schema, full_schema.copy().schema);
        assert_not_equals(full_schema, full_schema.copy());
    }

    pub fn mutation_namespace_type_returns_true_for_namespace_type_reachable_from_mutation_root(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 31").trim_indent());
        assert!(schema.is_mutation_namespace_type("MutationNamespace".to_owned()));
    }

    pub fn mutation_namespace_type_returns_true_for_nested_namespace_type_reachable_from_mutation_root(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 44").trim_indent());
        assert!(schema.is_mutation_namespace_type("MutationNamespace".to_owned()));
        assert!(schema.is_mutation_namespace_type("NestedMutationNamespace".to_owned()));
    }

    pub fn mutation_namespace_type_returns_false_for_query_namespace_type(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 59").trim_indent());
        assert_false(schema.is_mutation_namespace_type("QueryNamespace".to_owned()));
    }

    pub fn mutation_namespace_type_returns_false_for_mutation_field_type_without_namespace_directive(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 72").trim_indent());
        assert_false(schema.is_mutation_namespace_type("MutationResult".to_owned()));
    }

    pub fn mutation_namespace_type_returns_false_when_schema_has_no_mutation_root(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 85").trim_indent());
        assert_false(schema.is_mutation_namespace_type("QueryNamespace".to_owned()));
    }

    pub fn parent_field_helper_identifies_fields_marked_with_parent_directive(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 97").trim_indent());
        assert!(schema.is_parent_field("User".to_owned(), "parent".to_owned()));
        assert_false(schema.is_parent_field("User".to_owned(), "name".to_owned()));
        assert_eq!("Company".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 106"));
    }

    pub fn parent_directive_is_not_inherited_from_implemented_interface(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 112").trim_indent());
        assert_false(schema.is_parent_field("User".to_owned(), "parent".to_owned()));
    }

    fn mk_schema(&self, sdl: String) -> EngineSchema {
        return SchemaFactory::new()::from_sdl(sdl);
    }

    fn is_parent_field(&self, parent_type_name: String, field_name: String) -> bool { parent_field_definition(parent_type_name, field_name) != None }

    fn parent_field_type(&self, parent_type_name: String, field_name: String) -> Option<GraphQLOutputType> { todo!("translate SafeQualifiedExpression at Kotlin line 135") }

    fn parent_field_definition(&self, parent_type_name: String, field_name: String) -> Option<GraphQLFieldDefinition> { todo!("translate SafeQualifiedExpression at Kotlin line 141") }
}
