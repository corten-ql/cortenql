// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/ScopeDirectivesRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 9
pub struct ScopeDirectivesRule {
    validate_scope_consistency: bool,
    type_keyword: String,
    scopes: Option<Vec<String>>,
    expanded_scopes: HashSet<String>,
}

impl ScopeDirectivesRule {
    pub fn new(validate_scope_consistency: bool) -> Self {
        Self { validate_scope_consistency, type_keyword: todo!("derive property at Kotlin line 239"), scopes: todo!("derive property at Kotlin line 285"), expanded_scopes: todo!("derive property at Kotlin line 302") }
    }

    pub fn visit_field(&self, ctx: ValidationContext, field: Field) {
        if !field.has_applied_directive(TENANT_LOCAL_DIRECTIVE_NAME) { return };
        let type_name = field.containing_def.name;
        let location = SchemaLocation::of_field(type_name, field.name)::with_source_location(field.source_location);
        if todo!("translate IsExpression at Kotlin line 24") {
            ctx.report_error(ValidationErrorCodes::tenant_local_interface_field, todo!("translate StringTemplateExpression at Kotlin line 27") + format!("interface. @{} is not allowed on interface fields.", tenant_local_directive_name), location);
        };
        if field.is_override {
            ctx.report_error(ValidationErrorCodes::tenant_local_implemented_interface_field, todo!("translate StringTemplateExpression at Kotlin line 36") + format!("interface field. @{} is not allowed on fields inherited from interfaces.", tenant_local_directive_name), location);
        };
        if todo!("translate IsExpression at Kotlin line 42") {
            ctx.report_error(ValidationErrorCodes::tenant_local_field_type_not_scalar, todo!("translate StringTemplateExpression at Kotlin line 45") + todo!("translate StringTemplateExpression at Kotlin line 46") + "BackingData types.".to_owned(), location);
        };
    }

    pub fn visit_type_def(&self, ctx: ValidationContext, type_def: TypeDef) {
        if !self.validate_scope_consistency || type_def.name.starts_with("__".to_owned()) { return };
        validate_extension_scope_expansion(ctx, type_def);
        todo!("translate WhenExpression at Kotlin line 60");
    }

    fn validate_extension_scope_expansion(&self, ctx: ValidationContext, type_def: TypeDef) {
        let base_extension = type_def.extensions.todo!("translate CallExpression at Kotlin line 74").unwrap_or_else(|| return);
        let type_scopes = base_extension.expanded_scopes;
        if type_scopes.contains(WILDCARD_SCOPE) { return };
        todo!("translate ForExpression at Kotlin line 78");
    }

    fn validate_union_scopes(&self, ctx: ValidationContext, union: Union) {
        let base_extension = union.extensions.todo!("translate CallExpression at Kotlin line 101").unwrap_or_else(|| return);
        let union_scopes = base_extension.expanded_scopes;
        todo!("translate ForExpression at Kotlin line 104");
    }

    fn validate_output_record_scopes(&self, ctx: ValidationContext, output_record: OutputRecord) {
        let base_extension = output_record.extensions.todo!("translate CallExpression at Kotlin line 126").unwrap_or_else(|| return);
        let output_record_scopes = base_extension.expanded_scopes;
        validate_output_record_has_fields_in_every_scope(ctx, output_record, base_extension);
        todo!("translate ForExpression at Kotlin line 130");
    }

    fn validate_output_record_has_fields_in_every_scope(&self, ctx: ValidationContext, output_record: OutputRecord, base_extension: ExtensionWithSupers<KotlinAny, Field>) {
        todo!("translate ForExpression at Kotlin line 166");
    }

    fn validate_scoped_members_declare_scope(&self, ctx: ValidationContext, output_record: OutputRecord, extension: ExtensionWithSupers<KotlinAny, Field>) {
        if extension.has_applied_directive(SCOPE_DIRECTIVE_NAME) { return };
        let scoped_fields = extension.members.todo!("translate CallExpression at Kotlin line 192");
        let scoped_supers = extension.supers;
        if scoped_fields.is_empty() && scoped_supers.is_empty() { return };
        ctx.report_error(ValidationErrorCodes::object_or_interface_extension_scope_directive_missing, todo!("translate StringTemplateExpression at Kotlin line 198") + todo!("translate StringTemplateExpression at Kotlin line 199"), SchemaLocation::of_type(output_record.name)::with_source_location(extension.source_location));
    }

    fn validate_implemented_interface_fields_are_in_scope(&self, ctx: ValidationContext, output_record: OutputRecord, super_interface: Interface, extension_scopes: Vec<String>) {
        todo!("translate ForExpression at Kotlin line 210");
    }

    fn scoped_member_description(&self, scoped_fields: Vec<Field>, scoped_supers: Vec<Interface>) -> String { todo!("translate CallExpression at Kotlin line 230").join_to_string(" and ".to_owned()) }

    fn is_in_scope(&self, scope: String) -> bool { todo!("translate WhenExpression at Kotlin line 248") }

    fn is_tenant_local_equivalent_field(&self) -> bool { has_applied_directive(TENANT_LOCAL_DIRECTIVE_NAME) || has_applied_directive(PARENT_DIRECTIVE_NAME) || type_.base_type_def.name == BACKING_DATA_SCALAR_NAME }

    fn includes_scope(&self, scope: String) -> bool {
        let scopes = if scope.ends_with(PRIVATE_SCOPE_SUFFIX) {
            set_of(scope, scope.remove_suffix(PRIVATE_SCOPE_SUFFIX));
        } else {
            set_of(scope);
        };
        todo!("translate CallExpression at Kotlin line 276").todo!("translate CallExpression at Kotlin line 276");
        return false;
    }
}

pub struct ScopeDirectivesRule_Companion {
    backing_data_scalar_name: String,
    scope_directive_name: String,
    scope_to_argument: String,
    parent_directive_name: String,
    tenant_local_directive_name: String,
    private_scope_suffix: String,
    wildcard_scope: String,
}

impl ScopeDirectivesRule_Companion {
    pub fn new() -> Self {
        Self { backing_data_scalar_name: "BackingData".to_owned(), scope_directive_name: "scope".to_owned(), scope_to_argument: "to".to_owned(), parent_directive_name: "parent".to_owned(), tenant_local_directive_name: "tenantLocal".to_owned(), private_scope_suffix: ":private".to_owned(), wildcard_scope: "*".to_owned() }
    }
}
