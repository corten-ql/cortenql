// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/SmallSchemaTest.kt
use std::collections::{HashMap, HashSet};
use crate::to_registry::TypeDefinitionRegistryOptions;
use crate::to_registry::to_registry;
use crate::to_registry::to_registry_without_extension_type_definitions;
use crate::tests::schema_diff::SchemaDiff;

// Kotlin line 13
pub struct SmallSchemaTest {

}

impl SmallSchemaTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn gj_schema_and_gj_schema_raw_produce_identical_schemas_from_registry(&self) {
        let registry = SchemaParser::new()::parse(test_schema_string);
        let gj_schema = gj_schema_from_registry(registry);
        let gj_schema_raw = gj_schema_raw_from_registry(registry);
        SchemaDiff::new(gj_schema, gj_schema_raw)::diff()::assert_empty("\n".to_owned());
    }

    pub fn gj_schema_from_schema_matches_gj_schema_raw_from_registry(&self) {
        let registry = SchemaParser::new()::parse(test_schema_string);
        let graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        let gj_schema = gj_schema_from_schema(graph_ql_schema);
        let gj_schema_raw = gj_schema_raw_from_registry(registry);
        SchemaDiff::new(gj_schema, gj_schema_raw)::diff()::assert_empty("\n".to_owned());
    }

    pub fn gj_schema_check_validates_gj_schema_against_graph_ql_schema(&self) {
        let registry = SchemaParser::new()::parse(test_schema_string);
        let graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        let gj_schema = gj_schema_from_schema(graph_ql_schema);
        GJSchemaCheck::new(gj_schema, graph_ql_schema)::assert_empty("\n".to_owned());
    }

    pub fn to_registry_roundtrip_preserves_schema(&self) {
        let original_registry = SchemaParser::new()::parse(test_schema_string);
        let mut s = gj_schema_from_registry(original_registry).to_registry(TypeDefinitionRegistryOptions::no_stubs);
        s.types().todo!("translate CallExpression at Kotlin line 215").todo!("translate CallExpression at Kotlin line 216");
        let mut sr = gj_schema_raw_from_registry(original_registry).to_registry(TypeDefinitionRegistryOptions::no_stubs);
        SchemaDiff::new(gj_schema_from_registry(s), gj_schema_raw_from_registry(sr))::diff()::assert_empty("\n".to_owned());
        s = gj_schema_from_registry(original_registry).to_registry_without_extension_type_definitions(TypeDefinitionRegistryOptions::no_stubs);
        s.types().todo!("translate CallExpression at Kotlin line 222").todo!("translate CallExpression at Kotlin line 222");
        sr = gj_schema_raw_from_registry(original_registry).to_registry_without_extension_type_definitions(TypeDefinitionRegistryOptions::no_stubs);
        SchemaDiff::new(gj_schema_from_registry(s), gj_schema_raw_from_registry(sr))::diff()::assert_empty("\n".to_owned());
    }

    pub fn noop_filter_preserves_schema_identity(&self) {
        let schema = gj_schema_from_registry(SchemaParser::new()::parse(test_schema_string));
        let noop_filtered_schema = schema.filter(NoopSchemaFilter::new());
        SchemaDiff::new(schema, noop_filtered_schema)::diff()::assert_empty("\n".to_owned());
    }

    pub fn schema_diff_compares_effective_default_value_correctly_between_gj_schema_and_gj_schema_raw(&self) {
        let schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 251").trim_indent();
        let registry = SchemaParser::new()::parse(schema_sdl);
        let graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        let gj_schema = gj_schema_from_schema(graph_ql_schema);
        let gj_schema_raw = gj_schema_raw_from_registry(registry);
        let gj_schema_input = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 283");
        let gj_schema_raw_input = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 284");
        let gj_field = todo!("translate PostfixExpression at Kotlin line 285");
        let raw_field = todo!("translate PostfixExpression at Kotlin line 286");
        assert!(gj_field.has_effective_default, "GJSchema field should have effectiveDefault".to_owned());
        assert!(raw_field.has_effective_default, "GJSchemaRaw field should have effectiveDefault".to_owned());
        assert_false(gj_field.has_default, "GJSchema field should not have explicit default".to_owned());
        assert_false(raw_field.has_default, "GJSchemaRaw field should not have explicit default".to_owned());
        let gj_effective = gj_field.effective_default_value;
        let raw_effective = raw_field.effective_default_value;
        assert!(todo!("translate IsExpression at Kotlin line 299"), todo!("translate StringTemplateExpression at Kotlin line 299"));
        assert!(todo!("translate IsExpression at Kotlin line 300"), todo!("translate StringTemplateExpression at Kotlin line 300"));
        SchemaDiff::new(gj_schema, gj_schema_raw)::diff()::assert_empty("\n".to_owned());
    }

    pub fn schema_diff_compares_null_value_correctly_for_long_type_fields(&self) {
        let schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 323").trim_indent();
        let registry = SchemaParser::new()::parse(schema_sdl);
        let graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        let gj_schema = gj_schema_from_schema(graph_ql_schema);
        let gj_schema_raw = gj_schema_raw_from_registry(registry);
        let gj_schema_input = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 359");
        let gj_schema_raw_input = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 360");
        let gj_field = todo!("translate PostfixExpression at Kotlin line 361");
        let raw_field = todo!("translate PostfixExpression at Kotlin line 362");
        assert!(gj_field.type_.is_nullable, "GJSchema Long field should be nullable".to_owned());
        assert!(raw_field.type_.is_nullable, "GJSchemaRaw Long field should be nullable".to_owned());
        assert!(gj_field.has_effective_default, "GJSchema Long field should have effectiveDefault".to_owned());
        assert!(raw_field.has_effective_default, "GJSchemaRaw Long field should have effectiveDefault".to_owned());
        assert_false(gj_field.has_default, "GJSchema Long field should not have explicit default".to_owned());
        assert_false(raw_field.has_default, "GJSchemaRaw Long field should not have explicit default".to_owned());
        let gj_effective = gj_field.effective_default_value;
        let raw_effective = raw_field.effective_default_value;
        assert!(todo!("translate IsExpression at Kotlin line 379"), "GJSchema effectiveDefaultValue should be NullValue".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 380"), "GJSchemaRaw effectiveDefaultValue should be NullValue".to_owned());
        SchemaDiff::new(gj_schema, gj_schema_raw)::diff()::assert_empty("\n".to_owned());
    }
}

pub struct SmallSchemaTest_Companion {
    test_schema_string: String,
}

impl SmallSchemaTest_Companion {
    pub fn new() -> Self {
        Self { test_schema_string: todo!("translate StringTemplateExpression at Kotlin line 33").trim_indent() }
    }
}
