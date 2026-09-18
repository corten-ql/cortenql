// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/ApplicationOnlyDefinitionsRule.kt
use std::collections::{HashMap, HashSet};
use crate::schema_provenance::SchemaProvenance;
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 10
pub struct ApplicationOnlyDefinitionsRule {
    module_path_pattern: String,
}

impl ApplicationOnlyDefinitionsRule {
    pub fn new(module_path_pattern: String) -> Self {
        Self { module_path_pattern }
    }

    pub fn visit_directive(&self, ctx: ValidationContext, directive: Directive) {
        if is_module_location(directive.source_location) && todo!("translate SafeQualifiedExpression at Kotlin line 31") == None {
            ctx.report_error(ValidationErrorCodes::directive_defined_in_module, todo!("translate StringTemplateExpression at Kotlin line 34") + "Move directive definition to application-level schema.".to_owned(), SchemaLocation::of_directive(directive.name)::with_source_location(directive.source_location));
        };
    }

    pub fn visit_scalar(&self, ctx: ValidationContext, scalar: Scalar) {
        if is_module_location(scalar.source_location) && todo!("translate SafeQualifiedExpression at Kotlin line 45") == None {
            ctx.report_error(ValidationErrorCodes::scalar_defined_in_module, todo!("translate StringTemplateExpression at Kotlin line 48") + "Move scalar definition to application-level schema.".to_owned(), SchemaLocation::of_type(scalar.name)::with_source_location(scalar.source_location));
        };
    }

    fn is_module_location(&self, location: Option<SourceLocation>) -> bool { is_under_module_partition(location, self.module_path_pattern) }
}
