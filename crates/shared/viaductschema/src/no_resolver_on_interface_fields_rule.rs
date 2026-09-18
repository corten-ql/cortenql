// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/NoResolverOnInterfaceFieldsRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 10
pub trait NoResolverOnInterfaceFieldsRule {
    fn visit_field(&self, ctx: ValidationContext, field: Field) {
        let containing_def = field.containing_def;
        if todo!("translate IsExpression at Kotlin line 26") { return };
        if !field.has_applied_directive(DefaultDirective::resolver::directive_name) { return };
        ctx.report_error(ValidationErrorCodes::resolver_on_interface_field, todo!("translate StringTemplateExpression at Kotlin line 31") + todo!("translate StringTemplateExpression at Kotlin line 32"), SchemaLocation::of_field(containing_def.name, field.name)::with_source_location(field.source_location));
    }
}
