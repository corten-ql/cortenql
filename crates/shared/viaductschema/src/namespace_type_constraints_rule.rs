// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/NamespaceTypeConstraintsRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 10
pub struct NamespaceTypeConstraintsRule {
    pub conflicting_field_directives: HashSet<String>,
}

impl NamespaceTypeConstraintsRule {
    pub fn new(conflicting_field_directives: HashSet<String>) -> Self {
        Self { conflicting_field_directives }
    }

    pub fn visit_field(&self, ctx: ValidationContext, field: Field) {
        let base_type_def = field.type_.base_type_def;
        if !base_type_def.has_applied_directive(DIRECTIVE_NAME) { return };
        let parent_type = field.containing_def;
        let parent_type_name = parent_type.name;
        let field_name = field.name;
        if field.has_args {
            ctx.report_error(ValidationErrorCodes::namespace_type_field_has_args, todo!("translate StringTemplateExpression at Kotlin line 47") + format!("Fields with @{} types cannot take arguments.", directive_name), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        if field.type_.is_list {
            ctx.report_error(ValidationErrorCodes::namespace_type_field_is_list, todo!("translate StringTemplateExpression at Kotlin line 56") + format!("@{} types cannot appear in lists.", directive_name), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        if !field.type_.is_nullable {
            ctx.report_error(ValidationErrorCodes::namespace_type_field_is_non_null, todo!("translate StringTemplateExpression at Kotlin line 65") + "Namespace fields must be nullable.".to_owned(), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        let is_valid_parent = parent_type_name == todo!("translate SafeQualifiedExpression at Kotlin line 71") || parent_type_name == todo!("translate SafeQualifiedExpression at Kotlin line 72") || parent_type.has_applied_directive(DIRECTIVE_NAME);
        if !is_valid_parent {
            ctx.report_error(ValidationErrorCodes::namespace_type_invalid_parent, todo!("translate StringTemplateExpression at Kotlin line 77") + format!("but '{}' is not the root query/mutation type nor a @{} type.", parent_type_name, directive_name), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        let conflicting_directives = field.applied_directives.todo!("translate CallExpression at Kotlin line 84").todo!("translate CallExpression at Kotlin line 85").distinct();
        if conflicting_directives.is_not_empty() {
            let names = conflicting_directives.todo!("translate CallExpression at Kotlin line 88");
            ctx.report_error(ValidationErrorCodes::namespace_type_field_has_conflicting_resolver, todo!("translate StringTemplateExpression at Kotlin line 91") + format!("but also carries directive(s) that conflict with synthetic namespace resolution: {}. ", names) + "Remove the conflicting directive(s) — fields returning a namespace type are resolved by an ".to_owned() + "engine-registered synthetic namespace resolver. Apply these directives to a concrete child ".to_owned() + "field instead.".to_owned(), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
    }

    pub fn visit_union(&self, ctx: ValidationContext, union: Union) {
        union.possible_object_types.todo!("translate CallExpression at Kotlin line 105");
    }

    pub fn visit_object(&self, ctx: ValidationContext, obj: Object) {
        if !obj.has_applied_directive(DIRECTIVE_NAME) { return };
        CONFLICTING_TYPE_DIRECTIVES::todo!("translate CallExpression at Kotlin line 123")::todo!("translate CallExpression at Kotlin line 123");
        let inbound_fields = ctx.reverse_schema.inbound_fields(obj);
        if inbound_fields.len() != 1 {
            let message = if inbound_fields.is_empty() {
                todo!("translate StringTemplateExpression at Kotlin line 135");
            } else {
                let all_fields = inbound_fields.todo!("translate CallExpression at Kotlin line 137");
                todo!("translate StringTemplateExpression at Kotlin line 138");
            };
            ctx.report_error(ValidationErrorCodes::namespace_type_parent_count_not_one, message, SchemaLocation::of_type(obj.name));
        };
    }
}

pub struct NamespaceTypeConstraintsRule_Companion {
    pub directive_name: String,
    conflicting_type_directives: Inferred,
}

impl NamespaceTypeConstraintsRule_Companion {
    pub fn new() -> Self {
        Self { directive_name: "namespaceType".to_owned(), conflicting_type_directives: vec![DefaultDirective::connection::directive_name, DefaultDirective::edge::directive_name] }
    }
}
