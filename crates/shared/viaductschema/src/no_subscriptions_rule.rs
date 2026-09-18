// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/NoSubscriptionsRule.kt
use std::collections::{HashMap, HashSet};
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 8
pub struct NoSubscriptionsRule {

}

impl NoSubscriptionsRule {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn visit_schema(&self, ctx: ValidationContext) {
        let subscription_type = ctx.schema.subscription_type_def.unwrap_or_else(|| return);
        let tenant_fields = subscription_type.fields.todo!("translate CallExpression at Kotlin line 27");
        if tenant_fields.is_empty() { return };
        tenant_fields.todo!("translate CallExpression at Kotlin line 30");
    }
}
