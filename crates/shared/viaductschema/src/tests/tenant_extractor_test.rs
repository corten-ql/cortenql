// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/cli/TenantExtractorTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::utils_062e958d::create_schema_with_source_locations;

// Kotlin line 10
pub struct TenantExtractorTest {

}

impl TenantExtractorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn extract_tenant_returns_module_path_before_src(&self) {
        assert_eq!("modules/data/user".to_owned(), extract_tenant("modules/data/user/src/resources/User.graphqls".to_owned()));
    }

    pub fn extract_tenant_with_prefix_strips_the_prefix(&self) {
        assert_eq!("data/user".to_owned(), extract_tenant("modules/data/user/src/resources/User.graphqls".to_owned(), "modules/".to_owned()));
    }

    pub fn find_common_prefix_finds_longest_common_prefix(&self) {
        let paths = vec!["/home/user/repo/modules/foo/".to_owned(), "/home/user/repo/modules/bar/".to_owned(), "/home/user/repo/modules/baz/".to_owned()];
        assert_eq!("/home/user/repo/modules/".to_owned(), find_common_prefix(paths));
    }

    pub fn find_common_prefix_returns_root_for_divergent_paths(&self) {
        let paths = vec!["/foo/bar/".to_owned(), "/baz/qux/".to_owned()];
        assert_eq!("/".to_owned(), find_common_prefix(paths));
    }

    pub fn find_common_prefix_handles_single_path(&self) {
        let paths = vec!["/home/user/repo/modules/foo/".to_owned()];
        assert_eq!("/home/user/repo/modules/foo/".to_owned(), find_common_prefix(paths));
    }

    pub fn find_common_prefix_handles_empty_list(&self) {
        assert_eq!("".to_owned(), find_common_prefix(vec![]));
    }

    pub fn extract_tenant_handles_nested_src_directories(&self) {
        assert_eq!("project/module".to_owned(), extract_tenant("project/module/src/main/src/Schema.graphqls".to_owned()));
    }

    pub fn extract_tenant_returns_no_tenant_for_null_input(&self) {
        assert_eq!(NO_TENANT, extract_tenant(None));
    }

    pub fn extract_tenant_returns_no_tenant_for_path_without_src(&self) {
        assert_eq!(NO_TENANT, extract_tenant("/random/path/file.graphqls".to_owned()));
    }

    pub fn extract_tenant_returns_no_tenant_for_path_ending_at_src(&self) {
        assert_eq!(NO_TENANT, extract_tenant("module/src".to_owned()));
    }

    pub fn extract_tenant_returns_no_tenant_for_empty_string(&self) {
        assert_eq!(NO_TENANT, extract_tenant("".to_owned()));
    }

    pub fn extract_tenant_handles_simple_module_paths(&self) {
        assert_eq!("mymodule".to_owned(), extract_tenant("mymodule/src/Schema.graphqls".to_owned()));
    }

    pub fn type_def_tenant_returns_extracted_module_path_from_source_location(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 94")], todo!("translate StringTemplateExpression at Kotlin line 100").trim_indent());
        let foo_def = todo!("translate PostfixExpression at Kotlin line 105");
        assert_eq!("modules/user".to_owned(), foo_def.tenant);
    }

    pub fn type_def_tenant_returns_no_tenant_when_source_location_has_no_src_path(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 114")], todo!("translate StringTemplateExpression at Kotlin line 120").trim_indent());
        let foo_def = todo!("translate PostfixExpression at Kotlin line 125");
        assert_eq!(NO_TENANT, foo_def.tenant);
    }

    pub fn field_field_tenant_returns_module_path_from_field_s_containing_extension(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 136")], todo!("translate StringTemplateExpression at Kotlin line 142").trim_indent());
        let foo_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 147");
        let bar_field = todo!("translate PostfixExpression at Kotlin line 148");
        assert_eq!("modules/user".to_owned(), bar_field.field_tenant);
    }

    pub fn field_in_extension_returns_false_when_field_and_type_are_in_same_module(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 159")], todo!("translate StringTemplateExpression at Kotlin line 165").trim_indent());
        let foo_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 170");
        let bar_field = todo!("translate PostfixExpression at Kotlin line 171");
        assert_false(bar_field.in_extension);
    }

    pub fn field_in_extension_returns_true_when_field_is_in_different_module_than_type(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 179"), todo!("translate BinaryExpression at Kotlin line 184")], todo!("translate StringTemplateExpression at Kotlin line 190").trim_indent());
        let foo_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 195");
        let bar_field = todo!("translate PostfixExpression at Kotlin line 196");
        let baz_field = todo!("translate PostfixExpression at Kotlin line 197");
        assert_false(bar_field.in_extension, "bar should not be in extension (same module)".to_owned());
        assert!(baz_field.in_extension, "baz should be in extension (different module)".to_owned());
    }

    pub fn field_in_extension_returns_false_when_extension_is_in_same_module_as_type(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 207"), todo!("translate BinaryExpression at Kotlin line 212")], todo!("translate StringTemplateExpression at Kotlin line 218").trim_indent());
        let foo_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 223");
        let baz_field = todo!("translate PostfixExpression at Kotlin line 224");
        assert_false(baz_field.in_extension, "baz should not be in extension (same module)".to_owned());
    }

    pub fn field_has_external_type_returns_false_when_field_type_is_in_same_module(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 235")], todo!("translate StringTemplateExpression at Kotlin line 244").trim_indent());
        let foo_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 249");
        let bar_field = todo!("translate PostfixExpression at Kotlin line 250");
        assert_false(bar_field.has_external_type);
    }

    pub fn field_has_external_type_returns_true_when_field_type_is_in_different_module(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 259"), todo!("translate BinaryExpression at Kotlin line 264")], todo!("translate StringTemplateExpression at Kotlin line 270").trim_indent());
        let foo_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 275");
        let bar_field = todo!("translate PostfixExpression at Kotlin line 276");
        assert!(bar_field.has_external_type);
    }

    pub fn field_has_external_type_handles_wrapped_types_correctly(&self) {
        let schema = create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 285"), todo!("translate BinaryExpression at Kotlin line 290")], todo!("translate StringTemplateExpression at Kotlin line 296").trim_indent());
        let foo_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 301");
        let bars_field = todo!("translate PostfixExpression at Kotlin line 302");
        assert!(bars_field.has_external_type, "wrapped type Bar should still be external".to_owned());
    }
}
