// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/SchemaValidatorTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 13
pub struct SchemaValidatorTest {

}

impl SchemaValidatorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_rules_produces_no_errors(&self) {
        let schema = ViaductSchema::from_type_definition_registry("type Query { hello: String }".to_owned());
        let validator = SchemaValidator::new(vec![]);
        let errors = validator.validate(schema);
        errors.should_be_empty();
    }

    pub fn multiple_errors_are_collected(&self) {
        let multi_error_rule = todo!("translate ObjectLiteralExpression at Kotlin line 26");
        let schema = ViaductSchema::from_type_definition_registry("type Query { hello: String }".to_owned());
        let validator = SchemaValidator::new(vec![vec![multi_error_rule]]);
        let errors = validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 38");
        todo!("translate BinaryExpression at Kotlin line 39");
    }

    pub fn phases_execute_in_order(&self) {
        let execution_order = vec![];
        let phase1_rule = todo!("translate ObjectLiteralExpression at Kotlin line 46");
        let phase2_rule = todo!("translate ObjectLiteralExpression at Kotlin line 51");
        let schema = ViaductSchema::from_type_definition_registry("type Query { hello: String }".to_owned());
        let validator = SchemaValidator::new(vec![vec![phase1_rule], vec![phase2_rule]]);
        validator.validate(schema);
        todo!("translate BinaryExpression at Kotlin line 62");
    }

    pub fn schema_location_to_string_formats_correctly(&self) {
        todo!("translate BinaryExpression at Kotlin line 67");
        todo!("translate BinaryExpression at Kotlin line 68");
        todo!("translate BinaryExpression at Kotlin line 69");
    }

    pub fn schema_location_to_string_includes_source_location_when_available(&self) {
        let source_location = ViaductSchema::SourceLocation::new("schema.graphql".to_owned());
        let location = SchemaLocation::of_type("Query".to_owned())::with_source_location(source_location);
        todo!("translate BinaryExpression at Kotlin line 77");
        todo!("translate BinaryExpression at Kotlin line 78");
    }

    pub fn schema_location_to_string_omits_source_location_when_null(&self) {
        let location = SchemaLocation::of_field("Query".to_owned(), "hello".to_owned());
        todo!("translate BinaryExpression at Kotlin line 85");
    }

    pub fn validate_with_pre_constructed_context_collects_errors(&self) {
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 90");
        let schema = ViaductSchema::from_type_definition_registry("type Query { hello: String }".to_owned());
        let ctx = ValidationContext::new(schema);
        let validator = SchemaValidator::new(vec![vec![rule]]);
        let errors = validator.validate(ctx);
        todo!("translate BinaryExpression at Kotlin line 101");
        todo!("translate BinaryExpression at Kotlin line 102");
    }

    pub fn validate_with_context_accumulates_errors_from_multiple_validators(&self) {
        let rule1 = todo!("translate ObjectLiteralExpression at Kotlin line 107");
        let rule2 = todo!("translate ObjectLiteralExpression at Kotlin line 112");
        let schema = ViaductSchema::from_type_definition_registry("type Query { hello: String }".to_owned());
        let ctx = ValidationContext::new(schema);
        let validator1 = SchemaValidator::new(vec![vec![rule1]]);
        let validator2 = SchemaValidator::new(vec![vec![rule2]]);
        validator1.validate(ctx);
        let all_errors = validator2.validate(ctx);
        todo!("translate BinaryExpression at Kotlin line 125");
        todo!("translate BinaryExpression at Kotlin line 126");
    }

    pub fn validate_with_context_preserves_pre_existing_errors(&self) {
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 131");
        let schema = ViaductSchema::from_type_definition_registry("type Query { hello: String }".to_owned());
        let ctx = ValidationContext::new(schema);
        ctx.report_error("PRE_EXISTING".to_owned(), "Pre-existing error".to_owned(), SchemaLocation::of_type("Query".to_owned()));
        let validator = SchemaValidator::new(vec![vec![rule]]);
        let errors = validator.validate(ctx);
        todo!("translate BinaryExpression at Kotlin line 143");
        todo!("translate BinaryExpression at Kotlin line 144");
    }
}
