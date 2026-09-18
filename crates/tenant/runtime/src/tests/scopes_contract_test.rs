// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/scopes/ScopesContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_service_wiring::viaduct_builder::SchemaScopeInfo;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 10
pub struct ScopesContractTest {
    schema1: Inferred,
    schema2: Inferred,
}

impl ScopesContractTest {
    pub fn new() -> Self {
        Self { schema1: SchemaScopeInfo::Scoped::new("SCHEMA_ID_1".to_owned(), set_of("SCOPE1".to_owned())), schema2: SchemaScopeInfo::Scoped::new("SCHEMA_ID_2".to_owned(), set_of("SCOPE2".to_owned())) }
    }

    pub fn resolve_query_with_scope1_fields_against_schema_id_1_schema_succeeds(&self) {
        with_scoped_schemas(vec![self.schema1]);
        execute(todo!("translate StringTemplateExpression at Kotlin line 50").trim_indent(), self.schema1.schema_id).todo!("translate CallExpression at Kotlin line 58");
    }

    pub fn resolve_fails_to_run_query_with_scope2_fields_against_schema_id_1_schema(&self) {
        with_scoped_schemas(vec![self.schema1]);
        execute(todo!("translate StringTemplateExpression at Kotlin line 71").trim_indent(), self.schema1.schema_id).todo!("translate CallExpression at Kotlin line 79");
    }

    pub fn resolve_query_with_scope2_fields_fails_as_schema_id_2_is_not_registered(&self) {
        with_scoped_schemas(vec![self.schema1]);
        execute(todo!("translate StringTemplateExpression at Kotlin line 102").trim_indent(), SchemaId::none).todo!("translate CallExpression at Kotlin line 110");
    }

    pub fn resolve_scope1_fields_against_schema_id_1_schema_succeeds(&self) {
        with_scoped_schemas(vec![self.schema1, self.schema2]);
        execute(todo!("translate StringTemplateExpression at Kotlin line 129").trim_indent(), self.schema1.schema_id).todo!("translate CallExpression at Kotlin line 137");
    }

    pub fn resolve_scope2_fields_against_schema_id_2_schema_succeeds(&self) {
        with_scoped_schemas(vec![self.schema1, self.schema2]);
        execute(todo!("translate StringTemplateExpression at Kotlin line 150").trim_indent(), self.schema2.schema_id).todo!("translate CallExpression at Kotlin line 158");
    }
}
