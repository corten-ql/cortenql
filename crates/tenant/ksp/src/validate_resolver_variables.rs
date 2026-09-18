// Draft only. Source core/tenant/ksp/src/main/kotlin/viaduct/ksp/validation/ValidateResolverVariables.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::parsed_selections::ParsedSelections;
use vd_tenant_validation::i_validator::ErrorMessage;
use vd_tenant_validation::i_validator::IValidator;

// Kotlin line 13
pub struct ValidateResolverVariables {
    annotation_specs: Vec<ResolverAnnotationSpec>,
}

impl ValidateResolverVariables {
    pub fn new(annotation_specs: Vec<ResolverAnnotationSpec>) -> Self {
        Self { annotation_specs }
    }

    pub fn validate(&self) -> Vec<ErrorMessage> {
        let errors = vec![];
        self.annotation_specs.todo!("translate CallExpression at Kotlin line 27");
        return errors;
    }

    fn has_unresolved_fragment_spread(&self, spec: ResolverAnnotationSpec) -> bool { spec.fragments.todo!("translate CallExpression at Kotlin line 41") }

    fn collect_spread_names(&self, selection_sets: Vec<SelectionSet>) -> HashSet<String> {
        let names = HashSet::new();
        let queue = ArrayDeque::new(selection_sets);
        todo!("translate WhileExpression at Kotlin line 51");
        return names;
    }

    fn validate_variable_declarations(&self, spec: ResolverAnnotationSpec, errors: Vec<ErrorMessage>, defer_expansion_checks: bool) {
        spec.variables.todo!("translate CallExpression at Kotlin line 71");
    }

    fn validate_from_field(&self, path: Option<String>, spec: ResolverAnnotationSpec, variable: ResolverVariableSpec, fragment_type: ResolverFragmentType, errors: Vec<ErrorMessage>, defer_expansion_checks: bool) {
        if path == None { return };
        let prefix = todo!("translate StringTemplateExpression at Kotlin line 96");
        let field_name = todo!("translate StringTemplateExpression at Kotlin line 97");
        if path.is_blank() {
            errors.add(format!("{} has blank {}", prefix, field_name));
            return;
        };
        let matching_fragment = spec.fragments.todo!("translate CallExpression at Kotlin line 104");
        if matching_fragment == None {
            errors.add(todo!("translate StringTemplateExpression at Kotlin line 106"));
            return;
        };
        if defer_expansion_checks { return };
        let parsed = ParsedSelections::from_document(matching_fragment.metadata.type_name, matching_fragment.fragment_document());
        if parsed.filter_to_path(path.split(".".to_owned())) == None {
            errors.add(todo!("translate StringTemplateExpression at Kotlin line 114"));
        };
    }

    fn validate_variable_references(&self, spec: ResolverAnnotationSpec, errors: Vec<ErrorMessage>, defer_expansion_checks: bool) {
        let annotation_var_names = spec.variables.todo!("translate CallExpression at Kotlin line 126");
        let all_var_names = annotation_var_names + spec.variables_provider_var_names;
        let dupes = all_var_names.todo!("translate CallExpression at Kotlin line 130").each_count().todo!("translate CallExpression at Kotlin line 130").keys;
        if dupes.is_not_empty() {
            errors.add(todo!("translate StringTemplateExpression at Kotlin line 132"));
        };
        if spec.fragments.is_empty() {
            if all_var_names.is_not_empty() {
                errors.add(todo!("translate StringTemplateExpression at Kotlin line 138"));
            };
            return;
        };
        if defer_expansion_checks { return };
        let referenced_vars = todo!("translate CallExpression at Kotlin line 147");
        let all_producer_names = all_var_names.to_set();
        let unused_vars = all_producer_names - referenced_vars;
        if unused_vars.is_not_empty() {
            errors.add(todo!("translate StringTemplateExpression at Kotlin line 158"));
        };
        let unbound_vars = referenced_vars - all_producer_names;
        if unbound_vars.is_not_empty() {
            errors.add(todo!("translate StringTemplateExpression at Kotlin line 164"));
        };
    }
}
