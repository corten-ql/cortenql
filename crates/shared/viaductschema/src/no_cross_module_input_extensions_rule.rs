// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/NoCrossModuleInputExtensionsRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 9
pub struct NoCrossModuleInputExtensionsRule {
    module_path_prefix: String,
}

impl NoCrossModuleInputExtensionsRule {
    pub fn new(module_path_prefix: String) -> Self {
        Self { module_path_prefix }
    }

    pub fn visit_enum(&self, ctx: ValidationContext, enum_: Enum) {
        check_cross_module_extensions(ctx, enum_.extensions, enum_.name, "enum".to_owned());
    }

    pub fn visit_input(&self, ctx: ValidationContext, input: Input) {
        check_cross_module_extensions(ctx, input.extensions, input.name, "input".to_owned());
    }

    fn check_cross_module_extensions(&self, ctx: ValidationContext, extensions: Vec<Extension<KotlinAny, KotlinAny>>, type_name: String, type_keyword: String) {
        let base_extension = extensions.todo!("translate CallExpression at Kotlin line 52").unwrap_or_else(|| return);
        let base_tenant = tenant_from_location(base_extension.source_location, self.module_path_prefix);
        todo!("translate ForExpression at Kotlin line 55");
    }
}
