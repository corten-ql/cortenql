// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/ParentFieldConstraintsRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 10
pub struct ParentFieldConstraintsRule {
    pub conflicting_field_directives: HashSet<String>,
    resolver_directive_name: String,
}

impl ParentFieldConstraintsRule {
    pub fn new(conflicting_field_directives: HashSet<String>, resolver_directive_name: String) -> Self {
        Self { conflicting_field_directives, resolver_directive_name }
    }

    pub fn visit_field(&self, ctx: ValidationContext, field: Field) {
        if !field.has_applied_directive(DIRECTIVE_NAME) { return };
        let parent_type = field.containing_def;
        let parent_type_name = parent_type.name;
        let field_name = field.name;
        let field_base_type = field.type_.base_type_def;
        if !parent_type.is_output {
            ctx.report_error(ValidationErrorCodes::parent_field_on_non_output_type, format!("Field {}.{} is marked @{}, but parent fields can only be declared on object types.", parent_type_name, field_name, directive_name), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        if todo!("translate IsExpression at Kotlin line 44") {
            ctx.report_error(ValidationErrorCodes::parent_field_on_interface, format!("Field {}.{} is marked @{}, but parent fields cannot be declared on interfaces. ", parent_type_name, field_name, directive_name) + "Remove the field from the interface contract and declare it only on object types.".to_owned(), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        if field.is_override {
            ctx.report_error(ValidationErrorCodes::parent_field_implemented_interface_field, format!("Field {}.{} is marked @{} but implements an interface field. ", parent_type_name, field_name, directive_name) + format!("@{} is not allowed on fields inherited from interfaces.", directive_name), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        if !field_base_type.is_composite {
            ctx.report_error(ValidationErrorCodes::parent_field_type_not_composite, todo!("translate StringTemplateExpression at Kotlin line 65") + format!("@{} fields must return an object, interface, or union type.", directive_name), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        if field.has_args {
            ctx.report_error(ValidationErrorCodes::parent_field_has_args, format!("Field {}.{} is marked @{} but has arguments. @{} fields cannot take arguments.", parent_type_name, field_name, directive_name, directive_name), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        if field.type_.is_list {
            ctx.report_error(ValidationErrorCodes::parent_field_is_list, format!("Field {}.{} is marked @{} but returns a list. @{} fields cannot return lists.", parent_type_name, field_name, directive_name, directive_name), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        let conflicting_directives = field.applied_directives.todo!("translate CallExpression at Kotlin line 88").todo!("translate CallExpression at Kotlin line 89").distinct();
        if conflicting_directives.is_not_empty() {
            let names = conflicting_directives.todo!("translate CallExpression at Kotlin line 92");
            ctx.report_error(ValidationErrorCodes::parent_field_has_conflicting_resolver, format!("Field {}.{} is marked @{} but also carries directive(s) that override field resolution: {}. ", parent_type_name, field_name, directive_name, names) + format!("Remove the explicit resolver directive — @{} fields are resolved by the engine.", directive_name), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        let selective_resolver = nearest_selective_resolver_for_parent_target(ctx, field_base_type);
        if selective_resolver != None {
            ctx.report_error(ValidationErrorCodes::parent_field_target_has_selective_resolver, todo!("translate StringTemplateExpression at Kotlin line 105") + format!("but the nearest resolver that can produce that parent type is selective: {}. ", selective_resolver) + format!("@{} fields cannot target parent objects produced by selective resolvers.", directive_name), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
        };
        if todo!("translate IsExpression at Kotlin line 112") && field_base_type.is_composite {
            let parent_producer_fields = parent_producer_fields(ctx, parent_type);
            if !has_compatible_parent_producers(parent_producer_fields, field_base_type) {
                let producer_fields = parent_producer_fields.todo!("translate CallExpression at Kotlin line 118").todo!("translate CallExpression at Kotlin line 118");
                ctx.report_error(ValidationErrorCodes::parent_field_child_has_ambiguous_parent, todo!("translate StringTemplateExpression at Kotlin line 121") + format!("but '{}' must have at least one non-@{} producer field, ", parent_type_name, directive_name) + todo!("translate StringTemplateExpression at Kotlin line 123") + format!("Producer field(s): {}.", producer_fields), SchemaLocation::of_field(parent_type_name, field_name)::with_source_location(field.source_location));
            };
        };
    }

    fn parent_producer_fields(&self, ctx: ValidationContext, child_type: OutputRecord) -> Vec<Field> {
        let child_types = (vec![child_type] + child_type.possible_object_types).distinct();
        return child_types.todo!("translate CallExpression at Kotlin line 138").as_sequence().todo!("translate CallExpression at Kotlin line 140").todo!("translate CallExpression at Kotlin line 141").todo!("translate CallExpression at Kotlin line 142").todo!("translate CallExpression at Kotlin line 143").to_list();
    }

    fn has_compatible_parent_producers(&self, producer_fields: Vec<Field>, parent_target_type: TypeDef) -> bool { producer_fields.is_not_empty() && producer_fields.todo!("translate CallExpression at Kotlin line 151") }

    fn parent_producer_type_fits_target(&self, producer_type: OutputRecord, parent_target_object_types: HashSet<Object>) -> bool { parent_target_object_types.contains_all(producer_type.possible_object_types) }

    fn nearest_selective_resolver_for_parent_target(&self, ctx: ValidationContext, target_type: TypeDef) -> Option<String> {
        if !target_type.is_composite { return None };
        let target_types = (vec![target_type] + target_type.possible_object_types).distinct();
        return target_types.todo!("translate CallExpression at Kotlin line 168");
    }

    fn nearest_selective_inbound_field_resolver(&self, ctx: ValidationContext, type_: TypeDef, visited_types: HashSet<TypeDef>) -> Option<String> { ctx.reverse_schema.inbound_fields(type_).as_sequence().todo!("translate CallExpression at Kotlin line 184").todo!("translate CallExpression at Kotlin line 185").todo!("translate CallExpression at Kotlin line 186") }

    fn is_selective_resolver(&self) -> bool {
        let resolver_directive = applied_directives.todo!("translate CallExpression at Kotlin line 200").unwrap_or_else(|| return false);
        return vec!["isSelective".to_owned(), "selective".to_owned()].todo!("translate CallExpression at Kotlin line 201");
    }

    fn coordinate(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 206") }
}

pub struct ParentFieldConstraintsRule_Companion {
    pub directive_name: String,
}

impl ParentFieldConstraintsRule_Companion {
    pub fn new() -> Self {
        Self { directive_name: "parent".to_owned() }
    }
}
