// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/PluginScalarReferencesRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::schema_provenance::SchemaProvenance;
use crate::viaduct_schema::ViaductSchema;
use crate::graph_ql_built_ins::GraphQLBuiltIns;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 16
pub struct PluginScalarReferencesRuleTest {
    plugin: String,
    validator: Inferred,
}

impl PluginScalarReferencesRuleTest {
    pub fn new() -> Self {
        Self { plugin: "viaduct/schema/plugin/dev.example.federation/source/".to_owned(), validator: SchemaValidator::new(vec![vec![NoCustomScalarsRule::new(GraphQLBuiltIns::scalars + GraphQLBuiltIns::viaduct_scalars), PluginScalarReferencesRule::new()]]) }
    }

    pub fn same_supplier_may_declare_wrapped_arguments_across_files_and_tenant_may_apply_directives(&self) {
        let schema = schema(todo!("translate BinaryExpression at Kotlin line 25"), todo!("translate BinaryExpression at Kotlin line 26"), todo!("translate BinaryExpression at Kotlin line 27"), todo!("translate BinaryExpression at Kotlin line 28"), todo!("translate BinaryExpression at Kotlin line 29"));
        assert!(self.validator.validate(schema).is_empty());
        assert!(SchemaProvenance::is_plugin_scalar(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 34")));
    }

    pub fn return_and_input_positions_are_forbidden_even_for_the_defining_plugin(&self) {
        let errors = self.validator.validate(schema(todo!("translate BinaryExpression at Kotlin line 41")));
        assert_eq!(set_of(vec!["Query".to_owned(), "invalid".to_owned()], vec!["Input".to_owned(), "invalid".to_owned()], vec!["Interface".to_owned(), "invalid".to_owned()]), errors.todo!("translate CallExpression at Kotlin line 50").to_set());
        assert!(errors.todo!("translate CallExpression at Kotlin line 51"));
    }

    pub fn references_use_the_supplying_extension_rather_than_the_original_type_owner(&self) {
        let tenant = "viaduct/schema/module/catalog/source/extension.graphqls".to_owned();
        let other = "viaduct/schema/plugin/dev.example.other/source/extension.graphqls".to_owned();
        let errors = self.validator.validate(schema(todo!("translate BinaryExpression at Kotlin line 60"), todo!("translate BinaryExpression at Kotlin line 61"), todo!("translate BinaryExpression at Kotlin line 62"), todo!("translate BinaryExpression at Kotlin line 63")));
        assert_eq!(3, errors.len());
        assert_eq!(set_of(tenant, other, "viaduct/schema/plugin/dev.example.federation/generated/dev.example.other/directive.graphqls".to_owned()), errors.todo!("translate CallExpression at Kotlin line 69").to_set());
    }

    pub fn only_plugin_suppliers_may_define_scalars_and_standard_scalar_uses_stay_unrestricted(&self) {
        let errors = self.validator.validate(schema(todo!("translate BinaryExpression at Kotlin line 76"), todo!("translate BinaryExpression at Kotlin line 77")));
        assert_eq!(set_of("Custom".to_owned(), "Tenant".to_owned()), errors.todo!("translate CallExpression at Kotlin line 81").to_set());
        assert!(errors.todo!("translate CallExpression at Kotlin line 82"));
    }

    fn schema(&self, sources: (String, String)) -> ViaductSchema {
        let reader = MultiSourceReader::new_multi_source_reader();
        sources.todo!("translate CallExpression at Kotlin line 87");
        return ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(reader.build()));
    }
}
