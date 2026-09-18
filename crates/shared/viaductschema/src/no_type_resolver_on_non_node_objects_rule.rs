// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/NoTypeResolverOnNonNodeObjectsRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::utils::is_node;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 11
pub struct NoTypeResolverOnNonNodeObjectsRule {

}

impl NoTypeResolverOnNonNodeObjectsRule {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn visit_object(&self, ctx: ValidationContext, obj: Object) {
        if obj.is_node { return };
        todo!("translate ForExpression at Kotlin line 25");
    }
}
