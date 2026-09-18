// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/ScopeDirectivesRuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaValidationError;
use crate::schema_validator::SchemaValidator;
use crate::validation_error_codes::ValidationErrorCodes;

// Kotlin line 17
pub struct ScopeDirectivesRuleTest {
    preamble: String,
}

impl ScopeDirectivesRuleTest {
    pub fn new() -> Self {
        Self { preamble: todo!("translate StringTemplateExpression at Kotlin line 18").trim_indent() }
    }

    fn validate(&self, sdl: String) -> Vec<SchemaValidationError> {
        let full_sdl = format!("{}\n{}", self.preamble, sdl);
        let type_registry = SchemaParser::new()::parse(full_sdl);
        UnExecutableSchemaGenerator::make_un_executable_schema(type_registry);
        return SchemaValidator::new(vec![vec![ScopeDirectivesRule::new()]])::validate(ViaductSchema::from_type_definition_registry(type_registry));
    }

    pub fn valid_scope_directives_are_internally_consistent(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 37").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_tenant_local_fields_may_return_scalars_or_backing_data(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 76").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_tenant_local_fields_may_not_return_non_scalar_types(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 93").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 122");
        todo!("translate BinaryExpression at Kotlin line 128");
    }

    pub fn invalid_interface_fields_may_not_be_tenant_local(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 143").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 161");
        todo!("translate BinaryExpression at Kotlin line 164");
    }

    pub fn invalid_object_fields_inherited_from_interfaces_may_not_be_tenant_local(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 172").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 188");
        todo!("translate BinaryExpression at Kotlin line 191");
    }

    pub fn invalid_child_interface_fields_inherited_from_interfaces_may_not_be_tenant_local(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 199").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 220");
    }

    pub fn invalid_extension_scopes_cannot_expand_base_type_scopes(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 229").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 244");
        todo!("translate BinaryExpression at Kotlin line 247");
    }

    pub fn invalid_interface_must_have_a_field_in_every_declared_scope(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 255").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 269");
        todo!("translate BinaryExpression at Kotlin line 273");
    }

    pub fn invalid_object_must_have_a_field_in_every_declared_scope(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 282").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 295");
        todo!("translate BinaryExpression at Kotlin line 298");
    }

    pub fn invalid_tenant_local_fields_do_not_satisfy_scoped_field_requirement(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 306").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 321");
        todo!("translate BinaryExpression at Kotlin line 324");
    }

    pub fn invalid_parent_fields_do_not_satisfy_scoped_field_requirement(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 332").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 353");
        todo!("translate BinaryExpression at Kotlin line 356");
    }

    pub fn invalid_backing_data_fields_do_not_satisfy_scoped_field_requirement(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 364").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 379");
        todo!("translate BinaryExpression at Kotlin line 382");
    }

    pub fn valid_fields_with_out_of_scope_return_types_satisfy_scoped_field_requirement(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 390").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_implements_only_extension_does_not_need_to_declare_fields(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 411").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_parent_only_extension_does_not_need_to_declare_scope(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 434").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_backing_data_only_extension_does_not_need_to_declare_scope(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 461").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_union_extension_scopes_must_match_union_and_member_intersection(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 482").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 505");
        todo!("translate BinaryExpression at Kotlin line 509");
    }

    pub fn invalid_implemented_interface_extension_scopes_must_be_within_record_and_interface_intersection(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 520").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 541");
        todo!("translate BinaryExpression at Kotlin line 544");
    }

    pub fn invalid_fields_required_by_implemented_interfaces_must_be_in_implementation_scopes(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 554").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 579");
        todo!("translate BinaryExpression at Kotlin line 582");
    }

    pub fn valid_object_extensions_with_scope_declarations_are_accepted(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 590").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_interface_extensions_with_scope_declarations_are_accepted(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 615").trim_indent());
        errors.should_be_empty();
    }

    pub fn valid_tenant_local_only_object_extensions_do_not_require_scope_declarations(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 647").trim_indent());
        errors.should_be_empty();
    }

    pub fn invalid_tenant_local_interface_extension_fields_and_their_object_implementations_are_rejected(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 672").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 692");
    }

    pub fn invalid_object_extensions_with_non_tenant_local_fields_require_scope_declarations(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 701").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 721");
        todo!("translate BinaryExpression at Kotlin line 725");
    }

    pub fn invalid_interface_extensions_with_non_tenant_local_fields_require_scope_declarations(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 734").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 754");
        todo!("translate BinaryExpression at Kotlin line 757");
    }

    pub fn invalid_interface_extensions_adding_implemented_interfaces_require_scope_declarations(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 765").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 789");
        todo!("translate BinaryExpression at Kotlin line 792");
    }

    pub fn invalid_namespace_object_extensions_are_not_exempt_from_scope_declarations(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 801").trim_indent());
        todo!("translate BinaryExpression at Kotlin line 816");
        todo!("translate BinaryExpression at Kotlin line 817");
        todo!("translate BinaryExpression at Kotlin line 818");
    }
}
