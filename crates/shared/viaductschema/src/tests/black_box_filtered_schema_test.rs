// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/BlackBoxFilteredSchemaTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::invariants::check_viaduct_schema_invariants;
use crate::tests::schema_diff::SchemaDiff;
use crate::tests::test_schemas::TestSchemas;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 17
pub struct BlackBoxFilteredSchemaTest {

}

impl BlackBoxFilteredSchemaTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn assert_filtered_schema_preserves_content(&self, full_sdl: String) {
        let registry = SchemaParser::new()::parse(full_sdl);
        let original = ViaductSchema::from_type_definition_registry(registry);
        let filtered = original.filter(NoopSchemaFilter::new());
        let checker = FailureCollector::new();
        check_viaduct_schema_invariants(filtered, checker);
        SchemaDiff::new(original, filtered, checker)::diff();
        checker.assert_empty("\n".to_owned());
    }

    pub fn filtered_schema_preserves_directive_schemas(&self) {
        assert_all(TestSchemas::directive::todo!("translate CallExpression at Kotlin line 47"));
    }

    pub fn filtered_schema_preserves_enum_schemas(&self) {
        assert_all(TestSchemas::enum_::todo!("translate CallExpression at Kotlin line 57"));
    }

    pub fn filtered_schema_preserves_input_schemas(&self) {
        assert_all(TestSchemas::input::todo!("translate CallExpression at Kotlin line 67"));
    }

    pub fn filtered_schema_preserves_interface_schemas(&self) {
        assert_all(TestSchemas::interface::todo!("translate CallExpression at Kotlin line 77"));
    }

    pub fn filtered_schema_preserves_object_schemas(&self) {
        assert_all(TestSchemas::object::todo!("translate CallExpression at Kotlin line 87"));
    }

    pub fn filtered_schema_preserves_scalar_schemas(&self) {
        assert_all(TestSchemas::scalar::todo!("translate CallExpression at Kotlin line 97"));
    }

    pub fn filtered_schema_preserves_union_schemas(&self) {
        assert_all(TestSchemas::union::todo!("translate CallExpression at Kotlin line 107"));
    }

    pub fn filtered_schema_preserves_root_schemas(&self) {
        assert_all(TestSchemas::root::todo!("translate CallExpression at Kotlin line 117"));
    }

    pub fn filtered_schema_preserves_complex_schemas(&self) {
        assert_all(TestSchemas::complex::todo!("translate CallExpression at Kotlin line 127"));
    }

    pub fn filtered_schema_preserves_descriptions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 136").trim_indent();
        let registry = SchemaParser::new()::parse(sdl);
        let original = ViaductSchema::from_type_definition_registry(registry);
        let filtered = original.filter(NoopSchemaFilter::new());
        assert_eq!("A documented type".to_owned(), todo!("translate PostfixExpression at Kotlin line 157").description);
        assert_null(todo!("translate PostfixExpression at Kotlin line 158").description);
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 161");
        assert_eq!("A documented field".to_owned(), todo!("translate PostfixExpression at Kotlin line 162").description);
        assert_null(todo!("translate PostfixExpression at Kotlin line 163").description);
        let status_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 166");
        assert_eq!("Active status".to_owned(), todo!("translate PostfixExpression at Kotlin line 167").description);
        assert_null(todo!("translate PostfixExpression at Kotlin line 168").description);
    }
}
