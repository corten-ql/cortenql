// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/cli/RequiredSelectionSetValidatorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::resolver_params::ResolverParams;

// Kotlin line 16
pub struct RequiredSelectionSetValidatorTest {
    temp_dir: File,
}

impl RequiredSelectionSetValidatorTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 17") }
    }

    fn validate(&self, selections: String, type_name: String, is_query: bool, expanded_selections: String, field: Field, forbidden_selection_directives: HashSet<String>, current_tenant_module: Option<String>) -> Vec<String> { vec![].todo!("translate CallExpression at Kotlin line 125") }

    fn validate_parent_selections(&self, selections: String, type_name: String, is_query: bool, expanded_selections: String, current_tenant_module: Option<String>) -> Vec<String> { validate(selections, type_name, is_query, expanded_selections, field("Employee".to_owned(), "title".to_owned()), current_tenant_module) }

    fn parent_field_variable_error(&self, variables: String, parent_field_coordinate: String) -> String { format!("Required selection set for com.example.TestResolver (Employee.title) uses {} beneath ", variables) + format!("@parent field {}. Required selection sets may not use variables beneath a @parent field.", parent_field_coordinate) }

    fn parent_field_directive_error(&self, directives: String, parent_field_coordinate: String) -> String { format!("Required selection set for com.example.TestResolver (Employee.title) applies {} to ", directives) + format!("@parent field {}. Directives may not be applied to a @parent field or to inline fragments ", parent_field_coordinate) + "or fragment spreads that directly contain it.".to_owned() }

    fn validator(&self, forbidden_selection_directives: HashSet<String>, current_tenant_module: Option<String>) -> RequiredSelectionSetValidator {
        let schema_files = vec![schema_file("build/viaduct/centralSchema/partition/feature/graphql/schema.graphqls".to_owned(), FEATURE_SCHEMA_SDL), schema_file("build/viaduct/centralSchema/partition/other/graphql/schema.graphqls".to_owned(), OTHER_SCHEMA_SDL)];
        let type_definition_registry = schema_registry(schema_files);
        return RequiredSelectionSetValidator::new(UnExecutableSchemaGenerator::make_un_executable_schema(type_definition_registry), current_tenant_module, todo!("translate SafeQualifiedExpression at Kotlin line 179"), forbidden_selection_directives);
    }

    fn schema_registry(&self, schema_files: Vec<File>) -> TypeDefinitionRegistry { TypeDefinitionRegistry::new()::todo!("translate CallExpression at Kotlin line 185") }

    fn schema_file(&self, relative_path: String, sdl: String) -> File { File::new(self.temp_dir, relative_path)::todo!("translate CallExpression at Kotlin line 193") }

    pub fn valid_object_selection_set_on_parent_type_passes(&self) {
        let errors = validate("fragment Main on User { id name }".to_owned(), "User".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn rejects_defer_even_when_its_condition_is_false_and_the_selection_is_skipped(&self) {
        let errors = validate("fragment Main on User { friend { ... on User @skip(if: true) @defer(if: false) { name } } }".to_owned(), "User".to_owned(), None);
        assert_eq!(1, errors.len(), errors.join_to_string("\n".to_owned()));
        assert!(errors.single().contains("com.example.TestResolver (User.name)".to_owned()), errors.to_string());
        assert!(errors.single().contains("@defer is not allowed in required selection sets.".to_owned()), errors.to_string());
    }

    pub fn rejects_defer_in_fragments_referenced_by_required_selection_sets(&self) {
        let errors = validate("fragment Main on User { ...Outer }".to_owned(), "User".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 222").trim_indent());
        assert_eq!(1, errors.len(), errors.join_to_string("\n".to_owned()));
        assert!(errors.single().contains("@defer is not allowed in required selection sets.".to_owned()), errors.to_string());
        assert!(errors.single().contains("in fragment 'Inner' at 3:".to_owned()), errors.to_string());
    }

    pub fn rejects_defer_in_query_required_selection_sets(&self) {
        let errors = validate("fragment Main on Query { user(id: \"1\") { ... on User @defer { name } } }".to_owned(), "Query".to_owned(), true);
        assert_eq!(1, errors.len(), errors.join_to_string("\n".to_owned()));
        assert!(errors.single().contains("@defer is not allowed in required selection sets.".to_owned()), errors.to_string());
    }

    pub fn ignores_defer_in_fragments_not_used_by_the_required_selection_set(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 249").trim_indent(), "User".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn tenant_local_field_from_same_tenant_in_object_selection_set_passes(&self) {
        let errors = validate("fragment Main on User { tenantLocalName }".to_owned(), "User".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn public_field_from_another_tenant_in_object_selection_set_passes(&self) {
        let errors = validate("fragment Main on User { publicFromOther }".to_owned(), "User".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn tenant_local_field_from_another_tenant_in_object_selection_set_fails(&self) {
        let errors = validate("fragment Main on User { tenantLocalFromOther }".to_owned(), "User".to_owned());
        assert!(errors.todo!("translate CallExpression at Kotlin line 274"), errors.to_string());
        assert!(errors.todo!("translate CallExpression at Kotlin line 275"), errors.to_string());
        assert!(errors.todo!("translate CallExpression at Kotlin line 276"), errors.to_string());
    }

    pub fn selection_of_a_field_carrying_a_forbidden_directive_fails(&self) {
        let errors = validate("fragment Main on User { tombstonedName }".to_owned(), "User".to_owned(), set_of("tombstoned".to_owned()));
        assert_eq!(vec!["Required selection set for com.example.TestResolver (User.name) ".to_owned() + "selects User.tombstonedName, which carries @tombstoned. ".to_owned() + "Fields with this directive must not be selected.".to_owned()], errors);
    }

    pub fn selection_of_a_field_carrying_a_forbidden_directive_fails_without_tenant_local_ownership_validation(&self) {
        let errors = validate("fragment Main on User { tombstonedName }".to_owned(), "User".to_owned(), set_of("tombstoned".to_owned()), None);
        assert_eq!(vec!["Required selection set for com.example.TestResolver (User.name) ".to_owned() + "selects User.tombstonedName, which carries @tombstoned. ".to_owned() + "Fields with this directive must not be selected.".to_owned()], errors);
    }

    pub fn typename_selection_is_ignored_by_the_forbidden_directive_check(&self) {
        let errors = validate("fragment Main on User { __typename friend { __typename id } }".to_owned(), "User".to_owned(), set_of("tombstoned".to_owned()));
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn selection_of_a_field_carrying_a_forbidden_directive_passes_when_none_are_configured(&self) {
        let errors = validate("fragment Main on User { tombstonedName }".to_owned(), "User".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn valid_query_selection_set_on_root_query_type_passes(&self) {
        let errors = validate("fragment Main on Query { user(id: \"1\") { id } }".to_owned(), "Query".to_owned(), true);
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn tenant_local_field_from_another_tenant_in_query_selection_set_fails(&self) {
        let errors = validate("fragment Main on Query { user(id: \"1\") { tenantLocalFromOther } }".to_owned(), "Query".to_owned(), true, field("Query".to_owned(), "user".to_owned()));
        assert!(errors.todo!("translate CallExpression at Kotlin line 344"), errors.to_string());
    }

    pub fn object_selection_set_on_wrong_parent_type_fails(&self) {
        let errors = validate("fragment Main on Photo { url }".to_owned(), "User".to_owned());
        assert!(errors.todo!("translate CallExpression at Kotlin line 350"), errors.to_string());
    }

    pub fn query_selection_set_not_on_root_query_type_fails(&self) {
        let errors = validate("fragment Main on User { id }".to_owned(), "User".to_owned(), true);
        assert!(errors.todo!("translate CallExpression at Kotlin line 356"), errors.to_string());
    }

    pub fn mutation_resolver_with_query_selection_set_fails(&self) {
        let errors = validate("fragment Main on Query { user(id: \"1\") { id } }".to_owned(), "Query".to_owned(), true, field("Mutation".to_owned(), "createUser".to_owned()));
        assert!(errors.todo!("translate CallExpression at Kotlin line 367"), errors.to_string());
    }

    pub fn namespaced_mutation_resolver_with_query_selection_set_fails(&self) {
        let errors = validate("fragment Main on Query { user(id: \"1\") { id } }".to_owned(), "Query".to_owned(), true, field("MutationNamespace".to_owned(), "createUser".to_owned()));
        assert!(errors.todo!("translate CallExpression at Kotlin line 378"), errors.to_string());
    }

    pub fn mutation_resolver_with_object_selection_set_fails(&self) {
        let errors = validate("fragment Main on Mutation { createUser(name: \"x\") { id } }".to_owned(), "Mutation".to_owned());
        assert!(errors.todo!("translate CallExpression at Kotlin line 387"), errors.to_string());
    }

    pub fn namespaced_mutation_resolver_with_object_selection_set_fails(&self) {
        let errors = validate("fragment Main on MutationNamespace { createUser(name: \"x\") { id } }".to_owned(), "MutationNamespace".to_owned());
        assert!(errors.todo!("translate CallExpression at Kotlin line 396"), errors.to_string());
    }

    pub fn selection_referencing_unknown_field_fails_with_compilation_schema_hint(&self) {
        let errors = validate("fragment Main on User { notAField }".to_owned(), "User".to_owned());
        assert!(errors.todo!("translate CallExpression at Kotlin line 402"), errors.to_string());
        assert!(errors.todo!("translate CallExpression at Kotlin line 403"), errors.to_string());
        assert!(errors.todo!("translate CallExpression at Kotlin line 404"), errors.to_string());
    }

    pub fn unused_fragments_are_not_reported_as_errors(&self) {
        let errors = validate("fragment Main on User { id }".to_owned(), "User".to_owned(), "fragment Main on User { id }\nfragment Extra on User { name }".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn tenant_local_field_ownership_validation_ignores_unused_fragments(&self) {
        let errors = validate("fragment Main on User { id }".to_owned(), "User".to_owned(), "fragment Main on User { id }\nfragment Extra on User { tenantLocalFromOther }".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn tenant_local_field_ownership_validation_does_not_coerce_required_arguments_supplied_by_resolver_variables(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 434").trim_indent(), "ContextualUser".to_owned(), field("ContextualUser".to_owned(), "hasActiveHomeReservationWith".to_owned()));
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn schema_validation_runs_against_the_expanded_selections(&self) {
        let errors = validate("fragment Main on User { ...UserFields }".to_owned(), "User".to_owned(), "fragment Main on User { ...UserFields }\nfragment UserFields on User { bogusField }".to_owned());
        assert!(errors.todo!("translate CallExpression at Kotlin line 456"), errors.to_string());
    }

    pub fn tenant_local_field_ownership_validation_runs_against_the_expanded_selections(&self) {
        let errors = validate("fragment Main on User { ...UserFields }".to_owned(), "User".to_owned(), "fragment Main on User { ...UserFields }\nfragment UserFields on User { tenantLocalFromOther }".to_owned());
        assert!(errors.todo!("translate CallExpression at Kotlin line 466"), errors.to_string());
    }

    pub fn dotted_artifact_module_may_select_its_own_tenant_local_fields(&self) {
        let schema_files = vec![schema_file("viaduct/schema/module/catalog.pricing/source/schema.graphqls".to_owned(), FEATURE_SCHEMA_SDL), schema_file("viaduct/schema/module/catalog.inventory/source/schema.graphqls".to_owned(), OTHER_SCHEMA_SDL)];
        let registry = read_types_from_files(schema_files, self.temp_dir);
        let validator = RequiredSelectionSetValidator::new(UnExecutableSchemaGenerator::make_un_executable_schema(registry), "catalog/pricing".to_owned(), ViaductSchema::from_type_definition_registry(registry));
        let errors = vec![];
        validator.validate("fragment Main on User { tenantLocalName }".to_owned(), "fragment Main on User { tenantLocalName }".to_owned(), "User".to_owned(), false, field(), errors);
        assert!(errors.is_empty(), errors.to_string());
        validator.validate("fragment Main on User { tenantLocalFromOther }".to_owned(), "fragment Main on User { tenantLocalFromOther }".to_owned(), "User".to_owned(), false, field(), errors);
        assert_eq!(1, errors.len());
        assert!(errors.single().contains("User.tenantLocalFromOther".to_owned()), errors.to_string());
    }

    pub fn module_name_is_extracted_from_bazel_and_gradle_source_names(&self) {
        assert_eq!("foo/bar".to_owned(), module_name_from_source_name("/workspace/projects/viaduct/modules/foo/bar/schema/src/main/resources/graphql/schema.graphqls".to_owned()));
        assert_eq!("foo/bar".to_owned(), module_name_from_source_name("/workspace/build/viaduct/centralSchema/partition/foo.bar/graphql/schema.graphqls".to_owned()));
        assert_eq!("foo/bar".to_owned(), module_name_from_source_name("/workspace/build/viaduct/schemaPartition/foo/bar/graphql/schema.graphqls".to_owned()));
    }

    pub fn parent_field_selections_pass_schema_validation(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 509").trim_indent(), "User".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn parent_field_selections_still_validate_parent_fields(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 526").trim_indent(), "User".to_owned());
        assert!(errors.todo!("translate CallExpression at Kotlin line 537"), errors.to_string());
    }

    pub fn variable_in_an_argument_under_a_parent_field_fails(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 543").trim_indent());
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 552"), "Employee.parent".to_owned())], errors);
    }

    pub fn variable_in_a_conditional_directive_on_a_parent_field_fails(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 557"));
        assert_eq!(vec![parent_field_directive_error("@include".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn literal_conditional_directive_on_a_parent_field_fails(&self) {
        let errors = validate_parent_selections("fragment Main on Employee { parent @skip(if: false) { companyName } }".to_owned());
        assert_eq!(vec![parent_field_directive_error("@skip".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn non_conditional_directive_on_a_parent_field_fails(&self) {
        let errors = validate_parent_selections("fragment Main on Employee { parent @tag(name: \"a\") { companyName } }".to_owned());
        assert_eq!(vec![parent_field_directive_error("@tag".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn directive_on_a_parent_field_nested_under_another_parent_field_fails(&self) {
        let errors = validate_parent_selections("fragment Main on Employee { parent { parent @include(if: true) { id } } }".to_owned());
        assert_eq!(vec![parent_field_directive_error("@include".to_owned(), "Company.parent".to_owned())], errors);
    }

    pub fn variable_in_a_directive_on_an_inline_fragment_around_a_parent_field_fails(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 585"));
        assert_eq!(vec![parent_field_directive_error("@include".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn literal_directive_on_an_inline_fragment_around_a_parent_field_fails(&self) {
        let errors = validate_parent_selections("fragment Main on Employee { ... on Employee @tag(name: \"a\") { parent { companyName } } }".to_owned());
        assert_eq!(vec![parent_field_directive_error("@tag".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn directive_on_a_fragment_definition_containing_a_parent_field_fails(&self) {
        let errors = validate_parent_selections("fragment Main on Employee { ...EmployeeParent }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 601").trim_indent());
        assert_eq!(vec![parent_field_directive_error("@tag".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn directive_on_the_entry_fragment_definition_around_a_parent_field_fails(&self) {
        let errors = validate_parent_selections("fragment Main on Employee @tag(name: \"a\") { parent { companyName } }".to_owned());
        assert_eq!(vec![parent_field_directive_error("@tag".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn variable_in_a_directive_on_a_fragment_spread_around_a_parent_field_fails(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 620"), todo!("translate StringTemplateExpression at Kotlin line 621").trim_indent());
        assert_eq!(vec![parent_field_directive_error("@include".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn variable_under_a_parent_field_selected_inside_a_fragment_spread_fails(&self) {
        let errors = validate_parent_selections("fragment Main on Employee { ...EmployeeParent }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 634").trim_indent());
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 640"), "Employee.parent".to_owned())], errors);
    }

    pub fn variables_in_a_fragment_spread_under_a_parent_field_fail(&self) {
        let errors = validate_parent_selections("fragment Main on Employee { parent { ...CompanyFields } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 647").trim_indent());
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 653"), "Employee.parent".to_owned())], errors);
    }

    pub fn guarded_spread_of_a_shared_parent_fragment_fails_after_an_unguarded_spread(&self) {
        let errors = validate_holding_spreads("...EmployeeParent".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 660"));
        assert_eq!(vec![parent_field_directive_error("@include".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn guarded_spread_of_a_shared_parent_fragment_fails_before_an_unguarded_spread(&self) {
        let errors = validate_holding_spreads(todo!("translate StringTemplateExpression at Kotlin line 669"), "...EmployeeParent".to_owned());
        assert_eq!(vec![parent_field_directive_error("@include".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn inline_fragment_guard_around_a_later_spread_of_a_shared_parent_fragment_fails(&self) {
        let errors = validate_holding_spreads("...EmployeeParent".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 680"));
        assert_eq!(vec![parent_field_directive_error("@include".to_owned(), "Employee.parent".to_owned())], errors);
    }

    pub fn directives_from_different_spreads_of_a_shared_parent_fragment_are_reported_together(&self) {
        let errors = validate_holding_spreads(todo!("translate StringTemplateExpression at Kotlin line 689"), todo!("translate StringTemplateExpression at Kotlin line 690"));
        assert_eq!(vec![parent_field_directive_error("@skip, @include".to_owned(), "Employee.parent".to_owned())], errors);
    }

    fn validate_holding_spreads(&self, first: String, second: String) -> Vec<String> {
        let main = format!("fragment Main on Holding { a: companies { employees { {} } } b: companies { employees { {} } } }", first, second);
        return validate_parent_selections(main, "Holding".to_owned(), format!("{}\nfragment EmployeeParent on Employee { parent { companyName } }", main));
    }

    pub fn variable_in_an_inline_fragment_directive_under_a_parent_field_fails(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 710"));
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 712"), "Employee.parent".to_owned())], errors);
    }

    pub fn variable_under_a_parent_field_reached_through_other_fields_fails(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 718"), "Holding".to_owned());
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 722"), "Employee.parent".to_owned())], errors);
    }

    pub fn variable_under_nested_parent_fields_is_reported_once_at_the_outer_parent_field(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 727"));
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 729"), "Employee.parent".to_owned())], errors);
    }

    pub fn variable_under_a_parent_field_in_query_selections_fails(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 735"), "Query".to_owned(), true);
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 740"), "Employee.parent".to_owned())], errors);
    }

    pub fn parent_field_variables_are_checked_without_tenant_local_ownership_validation(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 746"), None);
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 750"), "Employee.parent".to_owned())], errors);
    }

    pub fn variable_in_a_non_conditional_directive_under_a_parent_field_fails(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 755"));
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 757"), "Employee.parent".to_owned())], errors);
    }

    pub fn variable_under_a_statically_skipped_selection_beneath_a_parent_field_fails(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 762"));
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 764"), "Employee.parent".to_owned())], errors);
    }

    pub fn directive_and_variable_violations_on_one_parent_field_are_both_reported(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 769"));
        assert_eq!(vec![parent_field_directive_error("@include".to_owned(), "Employee.parent".to_owned()), parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 774"), "Employee.parent".to_owned())], errors);
    }

    pub fn literal_directives_beneath_a_parent_field_pass(&self) {
        let errors = validate_parent_selections("fragment Main on Employee { parent { companyName @skip(if: false) ... @include(if: true) { id } } }".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn variables_beside_a_parent_field_pass(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 790").trim_indent());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn variables_on_the_field_directly_enclosing_a_parent_field_pass(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 807"), "Company".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn variable_under_a_parent_field_reached_through_an_interface_type_condition_fails(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 817"), "Organization".to_owned());
        assert_eq!(vec![parent_field_variable_error(todo!("translate StringTemplateExpression at Kotlin line 821"), "Company.parent".to_owned())], errors);
    }

    pub fn variables_on_fields_above_a_parent_field_pass(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 827"), "Holding".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn variables_on_inline_fragments_above_a_parent_field_s_enclosing_field_pass(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 837").trim_indent(), "Holding".to_owned());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn variables_on_fragment_spreads_above_a_parent_field_s_enclosing_field_pass(&self) {
        let errors = validate_parent_selections(todo!("translate StringTemplateExpression at Kotlin line 852"), "Holding".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 854").trim_indent());
        assert!(errors.is_empty(), errors.join_to_string("\n".to_owned()));
    }

    pub fn ordinary_fragment_with_arbitrary_type_condition_still_fails_schema_validation(&self) {
        let errors = validate(todo!("translate StringTemplateExpression at Kotlin line 866").trim_indent(), "User".to_owned());
        assert!(errors.todo!("translate CallExpression at Kotlin line 878"), errors.to_string());
    }
}

pub struct RequiredSelectionSetValidatorTest_Companion {
    feature_schema_sdl: String,
    other_schema_sdl: String,
}

impl RequiredSelectionSetValidatorTest_Companion {
    pub fn new() -> Self {
        Self { feature_schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 21").trim_indent(), other_schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 94").trim_indent() }
    }

    fn field(&self, type_name: String, field_name: String) -> Field { ResolverParams::Field::new("com.example.TestResolver".to_owned(), type_name, field_name, "com.example.bases.Base".to_owned(), false, false) }
}
