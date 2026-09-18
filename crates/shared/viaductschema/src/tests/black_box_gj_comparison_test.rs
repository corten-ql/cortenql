// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/BlackBoxGJComparisonTest.kt
use std::collections::{HashMap, HashSet};
use crate::invariants::check_viaduct_schema_invariants;
use crate::tests::schema_diff::SchemaDiff;
use crate::tests::test_schemas::TestSchemas;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 14
pub struct BlackBoxGJComparisonTest {

}

impl BlackBoxGJComparisonTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn assert_gj_implementations_agree(&self, full_sdl: String) {
        let registry = SchemaParser::new()::parse(full_sdl);
        let gj_schema_raw = gj_schema_raw_from_registry(registry);
        let graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        let gj_schema = gj_schema_from_schema(graph_ql_schema);
        let checker = FailureCollector::new();
        check_viaduct_schema_invariants(gj_schema_raw, checker);
        GJSchemaCheck::new(gj_schema, graph_ql_schema, checker);
        SchemaDiff::new(gj_schema_raw, gj_schema, checker)::diff();
        checker.assert_empty("\n".to_owned());
    }

    pub fn gj_comparison_for_directive_schemas(&self) {
        assert_all(filter_compatible(TestSchemas::directive).todo!("translate CallExpression at Kotlin line 51"));
    }

    pub fn gj_comparison_for_enum_schemas(&self) {
        assert_all(filter_compatible(TestSchemas::enum_).todo!("translate CallExpression at Kotlin line 61"));
    }

    pub fn gj_comparison_for_input_schemas(&self) {
        assert_all(filter_compatible(TestSchemas::input).todo!("translate CallExpression at Kotlin line 71"));
    }

    pub fn gj_comparison_for_interface_schemas(&self) {
        assert_all(filter_compatible(TestSchemas::interface).todo!("translate CallExpression at Kotlin line 81"));
    }

    pub fn gj_comparison_for_object_schemas(&self) {
        assert_all(filter_compatible(TestSchemas::object).todo!("translate CallExpression at Kotlin line 91"));
    }

    pub fn gj_comparison_for_scalar_schemas(&self) {
        assert_all(filter_compatible(TestSchemas::scalar).todo!("translate CallExpression at Kotlin line 101"));
    }

    pub fn gj_comparison_for_union_schemas(&self) {
        assert_all(filter_compatible(TestSchemas::union).todo!("translate CallExpression at Kotlin line 111"));
    }

    pub fn gj_comparison_for_root_schemas(&self) {
        assert_all(filter_compatible(TestSchemas::root).todo!("translate CallExpression at Kotlin line 121"));
    }

    pub fn gj_comparison_for_complex_schemas(&self) {
        assert_all(filter_compatible(TestSchemas::complex).todo!("translate CallExpression at Kotlin line 131"));
    }
}

pub struct BlackBoxGJComparisonTest_Companion {

}

impl BlackBoxGJComparisonTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn filter_compatible(&self, schemas: Vec<Case>) -> Vec<Case> { schemas.todo!("translate CallExpression at Kotlin line 26") }
}
