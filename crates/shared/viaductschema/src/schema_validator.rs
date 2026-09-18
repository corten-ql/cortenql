// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/SchemaValidator.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub struct SchemaValidator {
    phases: Vec<Vec<ValidationRule>>,
}

impl SchemaValidator {
    pub fn new(phases: Vec<Vec<ValidationRule>>) -> Self {
        Self { phases }
    }

    pub fn validate(&self, schema: ViaductSchema) -> Vec<SchemaValidationError> {
        let ctx = ValidationContext::new(schema);
        todo!("translate ForExpression at Kotlin line 16");
        return ctx.errors;
    }

    pub fn validate(&self, ctx: ValidationContext) -> Vec<SchemaValidationError> {
        todo!("translate ForExpression at Kotlin line 23");
        return ctx.errors;
    }
}
