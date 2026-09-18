// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/ValidationContextTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 13
pub struct ValidationContextTest {

}

impl ValidationContextTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn diagnostics_retain_the_reporting_rule_and_restore_attribution_after_callback_failure(&self) {
        let schema = ViaductSchema::from_type_definition_registry("type Query { hello: String }".to_owned());
        let ctx = ValidationContext::new(schema);
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 18");
        todo!("translate CallExpression at Kotlin line 24");
        ctx.report_error("OUTSIDE".to_owned(), "Outside traversal".to_owned(), SchemaLocation::new(vec![]));
        todo!("translate BinaryExpression at Kotlin line 27");
        todo!("translate BinaryExpression at Kotlin line 28");
    }

    pub fn walk_schema_visits_all_directives(&self) {
        let visited_directives = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 35");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 44").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 54");
    }

    pub fn walk_schema_visits_all_types(&self) {
        let visited_types = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 61");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 70").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 84");
        todo!("translate BinaryExpression at Kotlin line 85");
        todo!("translate BinaryExpression at Kotlin line 86");
        todo!("translate BinaryExpression at Kotlin line 87");
        todo!("translate BinaryExpression at Kotlin line 88");
        todo!("translate BinaryExpression at Kotlin line 89");
    }

    pub fn walk_schema_visits_fields_and_args(&self) {
        let visited_fields = vec![];
        let visited_args = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 97");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 113").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 124");
        todo!("translate BinaryExpression at Kotlin line 125");
    }

    pub fn report_error_adds_to_error_list(&self) {
        let schema = ViaductSchema::from_type_definition_registry("type Query { hello: String }".to_owned());
        let ctx = ValidationContext::new(schema);
        ctx.report_error("TEST_CODE".to_owned(), "Test message".to_owned(), SchemaLocation::of_type("Query".to_owned()));
        ctx.report_error("TEST_CODE_2".to_owned(), "Test message 2".to_owned(), SchemaLocation::of_field("Query".to_owned(), "hello".to_owned()));
        todo!("translate BinaryExpression at Kotlin line 136");
        todo!("translate BinaryExpression at Kotlin line 137");
        todo!("translate BinaryExpression at Kotlin line 138");
    }

    pub fn walk_schema_visits_scalars(&self) {
        let visited_scalars = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 145");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 154").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 164");
    }

    pub fn walk_schema_visits_enum_values(&self) {
        let visited_enum_values = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 171");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 180").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 190");
    }

    pub fn walk_schema_visits_unions(&self) {
        let visited_unions = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 197");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 206").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 218");
    }

    pub fn walk_schema_visits_interfaces(&self) {
        let visited_interfaces = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 225");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 234").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 245");
    }

    pub fn walk_schema_visits_objects(&self) {
        let visited_objects = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 252");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 261").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 271");
    }

    pub fn walk_schema_visits_enums(&self) {
        let visited_enums = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 278");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 287").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 297");
    }

    pub fn walk_schema_visits_directive_args(&self) {
        let visited_directive_args = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 304");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 313").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 323");
    }

    pub fn report_error_supports_warning_severity(&self) {
        let schema = ViaductSchema::from_type_definition_registry("type Query { hello: String }".to_owned());
        let ctx = ValidationContext::new(schema);
        ctx.report_error("WARN_CODE".to_owned(), "A warning".to_owned(), SchemaLocation::of_type("Query".to_owned()), Severity::warning);
        todo!("translate BinaryExpression at Kotlin line 333");
        todo!("translate BinaryExpression at Kotlin line 334");
    }

    pub fn walk_schema_visits_input_types(&self) {
        let visited_inputs = vec![];
        let rule = todo!("translate ObjectLiteralExpression at Kotlin line 341");
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 350").trim_indent();
        let schema = ViaductSchema::from_type_definition_registry(sdl);
        let ctx = ValidationContext::new(schema);
        ctx.walk_schema(vec![rule]);
        todo!("translate BinaryExpression at Kotlin line 360");
    }
}
