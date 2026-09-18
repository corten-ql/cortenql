// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/NamedFragmentValidator.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::document_parser::DocumentParser;
use crate::resolver_params::NamedFragmentDescriptor;

// Kotlin line 14
pub struct NamedFragmentValidator {
    schema: GraphQLSchema,
    pub forbidden_selection_directives: HashSet<String>,
    validator: Inferred,
    forbidden_directive_checker: Inferred,
}

impl NamedFragmentValidator {
    pub fn new(schema: GraphQLSchema, forbidden_selection_directives: HashSet<String>) -> Self {
        Self { schema, forbidden_selection_directives, validator: Validator::new(), forbidden_directive_checker: ForbiddenSelectionDirectiveChecker::new(schema, forbidden_selection_directives) }
    }

    pub fn validate(&self, fragment: NamedFragmentDescriptor, fragments_by_name: HashMap<String, String>, errors: Vec<String>) {
        let definition = todo!("translate TryExpression at Kotlin line 37");
        if definition == None {
            errors.add(todo!("translate StringTemplateExpression at Kotlin line 46"));
            return;
        };
        validate_grt_matches_type_condition(fragment, definition, errors);
        let document = Document::new_document()::definition(definition)::build();
        let expanded = FragmentSpreadCollector::append_reachable_external_fragments(document, fragments_by_name);
        if validate_against_schema(definition, expanded, errors) {
            validate_selected_fields(definition, expanded, errors);
        };
    }

    fn validate_grt_matches_type_condition(&self, fragment: NamedFragmentDescriptor, definition: FragmentDefinition, errors: Vec<String>) {
        let grt_type_name = fragment.grt_type_name.unwrap_or_else(|| return);
        let type_condition_name = definition.type_condition.name;
        if grt_type_name != type_condition_name {
            errors.add(todo!("translate StringTemplateExpression at Kotlin line 71") + format!("but its fragment text is on type '{}'. The GRT type argument must match ", type_condition_name) + "the fragment's 'on <Type>' condition.".to_owned());
        };
    }

    fn validate_against_schema(&self, definition: FragmentDefinition, expanded: Document, errors: Vec<String>) -> bool {
        let schema_errors = self.validator.validate_document(self.schema, expanded, todo!("translate LambdaExpression at Kotlin line 83"), Locale::english, QueryComplexityLimits::none).todo!("translate CallExpression at Kotlin line 84");
        schema_errors.todo!("translate CallExpression at Kotlin line 85");
        return schema_errors.is_empty();
    }

    fn validate_selected_fields(&self, definition: FragmentDefinition, expanded: Document, errors: Vec<String>) {
        if !self.forbidden_directive_checker.is_enabled { return };
        let root_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 97").unwrap_or_else(|| return);
        let fragments_by_name = expanded.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 98").java).todo!("translate CallExpression at Kotlin line 98");
        self.forbidden_directive_checker.violations(definition, root_type, fragments_by_name).todo!("translate CallExpression at Kotlin line 99");
    }
}

pub struct NamedFragmentValidator_Companion {
    filtered_errors: Inferred,
}

impl NamedFragmentValidator_Companion {
    pub fn new() -> Self {
        Self { filtered_errors: set_of(ValidationErrorType::unused_fragment) }
    }
}
