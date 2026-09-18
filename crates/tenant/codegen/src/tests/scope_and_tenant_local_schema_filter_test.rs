// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/graphql/schema/ScopeAndTenantLocalSchemaFilterTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_viaductschema::tests::schema_diff::SchemaDiff;

// Kotlin line 13
pub struct ScopeAndTenantLocalSchemaFilterTest {

}

impl ScopeAndTenantLocalSchemaFilterTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_scopes_filter(&self) {
        let schema = load_schema(schema_string);
        let scoped_schema = schema.filter(ScopeAndTenantLocalSchemaFilter::new(set_of("a".to_owned(), "b".to_owned())));
        let expected_scoped_schema = load_schema(filtered_schema_string);
        SchemaDiff::new(expected_scoped_schema, scoped_schema);
    }

    pub fn tenant_local_field_filter_removes_tenant_local_fields_without_applying_scopes(&self) {
        let schema = load_schema(schema_string);
        let filtered_schema = schema.filter(ScopeAndTenantLocalSchemaFilter::base_schema());
        let query = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 94");
        assert_null(query.field("tenantLocalField".to_owned()));
        assert_null(query.field("tenantLocalExtensionField".to_owned()));
        assert_not_null(query.field("f1".to_owned()));
        assert_not_null(query.field("f2".to_owned()));
        assert_not_null(query.field("f3".to_owned()));
        assert_not_null(query.field("f4".to_owned()));
    }

    pub fn bypass_policy_check_directive_filtering_is_opt_in(&self) {
        let schema = load_schema(todo!("translate StringTemplateExpression at Kotlin line 106").trim_indent());
        let default_schema = schema.filter(ScopeAndTenantLocalSchemaFilter::new(set_of("a".to_owned())));
        let filtered_schema = schema.filter(ScopeAndTenantLocalSchemaFilter::new(set_of("a".to_owned()), true));
        assert_not_null(default_schema.directives["bypassPolicyCheck".to_owned()]);
        assert_null(filtered_schema.directives["bypassPolicyCheck".to_owned()]);
        assert_not_null(filtered_schema.directives["scope".to_owned()]);
    }

    pub fn scope_filter_removes_backing_data_fields_without_explicit_tenant_local_directive(&self) {
        let schema = load_schema(todo!("translate StringTemplateExpression at Kotlin line 132").trim_indent());
        let filtered_schema = schema.filter(ScopeAndTenantLocalSchemaFilter::new(set_of("a".to_owned())));
        let query = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 157");
        assert_not_null(query.field("publicField".to_owned()));
        assert_not_null(query.field("object".to_owned()));
        assert_null(query.field("backingDataField".to_owned()));
        let object_with_backing_data = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 161");
        assert_not_null(object_with_backing_data.field("publicField".to_owned()));
        assert_null(object_with_backing_data.field("backingDataField".to_owned()));
        assert_null(object_with_backing_data.field("backingDataExtensionField".to_owned()));
    }

    pub fn base_schema_filter_removes_backing_data_fields_without_explicit_tenant_local_directive(&self) {
        let schema = load_schema(todo!("translate StringTemplateExpression at Kotlin line 170").trim_indent());
        let filtered_schema = schema.filter(ScopeAndTenantLocalSchemaFilter::base_schema());
        let query = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 185");
        assert_not_null(query.field("publicField".to_owned()));
        assert_null(query.field("backingDataField".to_owned()));
    }

    pub fn parent_fields_are_hidden_from_base_and_scoped_schemas(&self) {
        let schema = load_schema(todo!("translate StringTemplateExpression at Kotlin line 193").trim_indent());
        let base_query = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 212");
        let scoped_query = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 214");
        assert_not_null(base_query.field("publicField".to_owned()));
        assert_null(base_query.field("parent".to_owned()));
        assert_null(base_query.field("extensionParent".to_owned()));
        assert_not_null(scoped_query.field("publicField".to_owned()));
        assert_null(scoped_query.field("parent".to_owned()));
        assert_null(scoped_query.field("extensionParent".to_owned()));
    }

    fn load_schema(&self, schema: String) -> Inferred { ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(schema)) }

    pub fn tear_down(&self) {
        unmockk_all();
    }
}

pub struct ScopeAndTenantLocalSchemaFilterTest_Companion {
    schema_string: String,
    filtered_schema_string: String,
}

impl ScopeAndTenantLocalSchemaFilterTest_Companion {
    pub fn new() -> Self {
        Self { schema_string: todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent(), filtered_schema_string: todo!("translate StringTemplateExpression at Kotlin line 55").trim_indent() }
    }
}
