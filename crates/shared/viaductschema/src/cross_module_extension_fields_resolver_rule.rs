// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/CrossModuleExtensionFieldsResolverRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 9
pub struct CrossModuleExtensionFieldsResolverRule {
    module_path_prefix: String,
}

impl CrossModuleExtensionFieldsResolverRule {
    pub fn new(module_path_prefix: String) -> Self {
        Self { module_path_prefix }
    }

    pub fn visit_object(&self, ctx: ValidationContext, obj: Object) {
        let base_extension = obj.extensions.todo!("translate CallExpression at Kotlin line 33").unwrap_or_else(|| return);
        let base_module = tenant_from_location(base_extension.source_location, self.module_path_prefix).unwrap_or_else(|| return);
        todo!("translate ForExpression at Kotlin line 36");
    }
}

pub struct CrossModuleExtensionFieldsResolverRule_Companion {
    resolver_directive: String,
}

impl CrossModuleExtensionFieldsResolverRule_Companion {
    pub fn new() -> Self {
        Self { resolver_directive: "resolver".to_owned() }
    }
}
