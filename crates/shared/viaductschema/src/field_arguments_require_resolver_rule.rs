// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/FieldArgumentsRequireResolverRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 10
pub struct FieldArgumentsRequireResolverRule {
    resolver_directive_name: String,
    namespace_type_directive_name: String,
}

impl FieldArgumentsRequireResolverRule {
    pub fn new(resolver_directive_name: String, namespace_type_directive_name: String) -> Self {
        Self { resolver_directive_name, namespace_type_directive_name }
    }

    pub fn visit_field(&self, ctx: ValidationContext, field: Field) {
        let parent_type = field.containing_def;
        if todo!("translate IsExpression at Kotlin line 25") { return };
        if !field.has_args { return };
        if field.has_applied_directive(self.resolver_directive_name) { return };
        if field.type_.base_type_def.has_applied_directive(self.namespace_type_directive_name) { return };
        ctx.report_error(ValidationErrorCodes::field_with_args_missing_resolver, todo!("translate StringTemplateExpression at Kotlin line 32") + format!("Object fields with arguments must declare @{}.", self.resolver_directive_name), SchemaLocation::of_field(parent_type.name, field.name)::with_source_location(field.source_location));
    }
}
