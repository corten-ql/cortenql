// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/NoCustomScalarsRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::graph_ql_built_ins::GraphQLBuiltIns;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 17
pub struct NoCustomScalarsRuleTest {

}

impl NoCustomScalarsRuleTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_pass_when_schema_only_uses_built_in_scalars(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 20").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let validator = SchemaValidator::new(vec![vec![NoCustomScalarsRule::new()]]);
        let errors = validator.validate(schema);
        errors.should_be_empty();
    }

    pub fn default_validation_accepts_every_scalar_recognized_by_the_schema_factory(&self) {
        let sdl = DefaultSchemaFactory::default_scalars()::todo!("translate CallExpression at Kotlin line 39") + "\ntype Query { value: ID }".to_owned();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let errors = DefaultSchemaValidator::new()::validate(schema);
        errors.todo!("translate CallExpression at Kotlin line 44").should_be_empty();
    }

    pub fn should_fail_when_schema_defines_custom_scalar(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 49").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let validator = SchemaValidator::new(vec![vec![NoCustomScalarsRule::new()]]);
        let errors = validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 60");
        todo!("translate BinaryExpression at Kotlin line 61");
        todo!("translate BinaryExpression at Kotlin line 62");
        todo!("translate BinaryExpression at Kotlin line 63");
    }

    pub fn error_location_includes_source_location_when_loaded_from_file(&self) {
        let schema_url = todo!("translate PostfixExpression at Kotlin line 68");
        let schema = ViaductSchema::from_type_definition_registry(vec![schema_url]);
        let validator = SchemaValidator::new(vec![vec![NoCustomScalarsRule::new()]]);
        let errors = validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 74");
        todo!("translate BinaryExpression at Kotlin line 75");
    }

    pub fn should_report_multiple_errors_when_schema_defines_multiple_custom_scalars(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 80").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let validator = SchemaValidator::new(vec![vec![NoCustomScalarsRule::new()]]);
        let errors = validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 93");
        todo!("translate BinaryExpression at Kotlin line 94");
    }

    pub fn should_include_allowed_scalars_in_error_message(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 99").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let validator = SchemaValidator::new(vec![vec![NoCustomScalarsRule::new()]]);
        let errors = validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 108");
        todo!("translate BinaryExpression at Kotlin line 109");
        todo!("translate BinaryExpression at Kotlin line 110");
        todo!("translate BinaryExpression at Kotlin line 111");
        todo!("translate BinaryExpression at Kotlin line 112");
    }

    pub fn should_match_allowed_scalars_case_insensitively(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 117").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let validator = SchemaValidator::new(vec![vec![NoCustomScalarsRule::new()]]);
        let errors = validator.validate(schema);
        errors.should_be_empty();
    }

    pub fn should_allow_scalar_when_included_in_custom_built_in_scalars_set(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 132").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let custom_built_in_scalars = GraphQLBuiltIns::scalars + "DateTime".to_owned();
        let validator = SchemaValidator::new(vec![vec![NoCustomScalarsRule::new(custom_built_in_scalars)]]);
        let errors = validator.validate(schema);
        errors.should_be_empty();
    }
}
