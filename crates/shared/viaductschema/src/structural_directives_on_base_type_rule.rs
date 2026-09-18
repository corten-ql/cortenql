// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/StructuralDirectivesOnBaseTypeRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 9
pub struct StructuralDirectivesOnBaseTypeRule {

}

impl StructuralDirectivesOnBaseTypeRule {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn visit_object(&self, ctx: ValidationContext, obj: Object) {
        todo!("translate ForExpression at Kotlin line 25");
    }
}

pub struct StructuralDirectivesOnBaseTypeRule_Companion {
    structural_directives: Inferred,
}

impl StructuralDirectivesOnBaseTypeRule_Companion {
    pub fn new() -> Self {
        Self { structural_directives: set_of("connection".to_owned(), "edge".to_owned(), "namespaceType".to_owned()) }
    }
}
