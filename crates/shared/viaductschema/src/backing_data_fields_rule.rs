// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/BackingDataFieldsRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 9
pub struct BackingDataFieldsRule {

}

impl BackingDataFieldsRule {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn visit_field(&self, ctx: ValidationContext, field: Field) {
        let is_backing_data_type = field.type_.base_type_def.name == BACKING_DATA_SCALAR;
        let has_backing_data_directive = field.has_applied_directive(BACKING_DATA_DIRECTIVE);
        let uses_backing_data = is_backing_data_type || has_backing_data_directive;
        let type_name = field.containing_def.name;
        let field_name = field.name;
        todo!("translate WhenExpression at Kotlin line 31");
    }
}

pub struct BackingDataFieldsRule_Companion {
    backing_data_scalar: String,
    backing_data_directive: String,
}

impl BackingDataFieldsRule_Companion {
    pub fn new() -> Self {
        Self { backing_data_scalar: "BackingData".to_owned(), backing_data_directive: "backingData".to_owned() }
    }
}
