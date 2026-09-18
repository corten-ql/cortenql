// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/IdOfTypeValidationRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::utils::is_node;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 10
pub struct IdOfTypeValidationRule {

}

impl IdOfTypeValidationRule {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn visit_field(&self, ctx: ValidationContext, field: Field) {
        let type_name = get_id_of_type_name(field.applied_directives).unwrap_or_else(|| return);
        let location = SchemaLocation::of_field(field.containing_def.name, field.name)::with_source_location(field.source_location);
        check_type(ctx, type_name, location);
    }

    pub fn visit_field_arg(&self, ctx: ValidationContext, arg: FieldArg) {
        let type_name = get_id_of_type_name(arg.applied_directives).unwrap_or_else(|| return);
        let field = arg.containing_def;
        let location = SchemaLocation::new(vec![field.containing_def.name, field.name, arg.name])::with_source_location(arg.source_location);
        check_type(ctx, type_name, location);
    }

    fn get_id_of_type_name(&self, directives: Vec<AppliedDirective<KotlinAny>>) -> Option<String> {
        let id_of_directive = directives.todo!("translate CallExpression at Kotlin line 41").unwrap_or_else(|| return None);
        return todo!("translate SafeQualifiedExpression at Kotlin line 42");
    }

    fn check_type(&self, ctx: ValidationContext, type_name: String, location: SchemaLocation) {
        let type_def = ctx.schema.types[type_name];
        if type_def == None {
            ctx.report_error(ValidationErrorCodes::id_of_type_not_found, format!("@idOf(type: \"{}\") references undefined type `{}`", type_name, type_name), location);
        } else { if !type_def.is_node {
            ctx.report_error(ValidationErrorCodes::id_of_type_not_node, format!("@idOf(type: \"{}\") references non-Node type `{}`", type_name, type_name), location);
        } };
    }
}

pub struct IdOfTypeValidationRule_Companion {
    id_of_directive: String,
}

impl IdOfTypeValidationRule_Companion {
    pub fn new() -> Self {
        Self { id_of_directive: "idOf".to_owned() }
    }
}
