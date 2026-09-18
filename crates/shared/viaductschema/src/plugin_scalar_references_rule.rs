// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/PluginScalarReferencesRule.kt
use std::collections::{HashMap, HashSet};
use crate::schema_provenance::SchemaProvenance;
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 10
pub struct PluginScalarReferencesRule {

}

impl PluginScalarReferencesRule {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn visit_field(&self, ctx: ValidationContext, field: Field) {
        assert!(ctx, field, false, SchemaLocation::of_field(field.containing_def.name, field.name));
    }

    pub fn visit_field_arg(&self, ctx: ValidationContext, arg: FieldArg) {
        let field = arg.containing_def;
        assert!(ctx, arg, true, SchemaLocation::new(vec![field.containing_def.name, field.name, arg.name]));
    }

    pub fn visit_directive_arg(&self, ctx: ValidationContext, arg: DirectiveArg) {
        assert!(ctx, arg, true, SchemaLocation::new(vec![todo!("translate StringTemplateExpression at Kotlin line 30"), arg.name]));
    }

    fn check(&self, ctx: ValidationContext, declaration: HasDefaultValue, is_argument: bool, location: SchemaLocation) {
        let scalar = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 39").unwrap_or_else(|| return);
        if !SchemaProvenance::is_plugin_scalar(scalar) { return };
        let owner = todo!("translate SafeQualifiedExpression at Kotlin line 41");
        let supplier = todo!("translate SafeQualifiedExpression at Kotlin line 42");
        if !is_argument || supplier != owner {
            ctx.report_error(ValidationErrorCodes::plugin_scalar_reference_not_allowed, todo!("translate StringTemplateExpression at Kotlin line 46") + todo!("translate StringTemplateExpression at Kotlin line 47"), location.with_source_location(declaration.source_location));
        };
    }
}
