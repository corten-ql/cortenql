// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/ValidationContext.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_reverse_schema::ViaductReverseSchema;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 6
pub struct ValidationContext {
    pub schema: ViaductSchema,
    pub reverse_schema: ViaductReverseSchema,
    reported_errors: Inferred,
    current_rule: Option<ValidationRule>,
    pub errors: Vec<SchemaValidationError>,
    pub errors_by_rule: Vec<(Option<ValidationRule>, SchemaValidationError)>,
}

impl ValidationContext {
    pub fn new(schema: ViaductSchema) -> Self {
        Self { schema, reverse_schema: todo!("derive property at Kotlin line 14"), reported_errors: vec![], current_rule: None, errors: todo!("derive property at Kotlin line 27"), errors_by_rule: todo!("derive property at Kotlin line 29") }
    }

    pub fn report_error(&self, code: String, message: String, location: SchemaLocation, severity: Severity) {
        self.reported_errors.add(todo!("translate BinaryExpression at Kotlin line 37"));
    }

    pub fn walk_schema(&self, rules: Vec<ValidationRule>) -> Inferred { todo!("translate CallExpression at Kotlin line 43") }

    pub fn walk_schema(&self, rules: Vec<ValidationRule>, invoke_rule: Box<dyn Fn(ValidationRule, Inferred) -> Inferred>) {
        todo!("translate CallExpression at Kotlin line 50");
        self.schema.directives.values.todo!("translate CallExpression at Kotlin line 53");
        self.schema.types.values.todo!("translate CallExpression at Kotlin line 61");
    }

    fn walk_record_fields(&self, record: Record, rules: Vec<ValidationRule>, invoke_rule: Box<dyn Fn(ValidationRule, Inferred) -> Inferred>) {
        record.fields.todo!("translate CallExpression at Kotlin line 101");
    }

    fn visit_rules(&self, rules: Vec<ValidationRule>, invoke_rule: Box<dyn Fn(ValidationRule, Inferred) -> Inferred>, visit: Box<dyn Fn(ValidationRule) -> ()>) {
        rules.todo!("translate CallExpression at Kotlin line 114");
    }
}
