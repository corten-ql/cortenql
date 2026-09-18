// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/GraphQLOperationValidator.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::document_parser::DocumentParser;
use crate::resolver_params::OperationDescriptor;
use crate::resolver_params::OperationKind;

// Kotlin line 16
pub struct GraphQLOperationValidator {
    schema: GraphQLSchema,
    pub forbidden_selection_directives: HashSet<String>,
    validator: Inferred,
    forbidden_directive_checker: Inferred,
}

impl GraphQLOperationValidator {
    pub fn new(schema: GraphQLSchema, forbidden_selection_directives: HashSet<String>) -> Self {
        Self { schema, forbidden_selection_directives, validator: Validator::new(), forbidden_directive_checker: ForbiddenSelectionDirectiveChecker::new(schema, forbidden_selection_directives) }
    }

    pub fn validate(&self, operation: OperationDescriptor, fragments_by_name: HashMap<String, String>, errors: Vec<String>) {
        let document = todo!("translate TryExpression at Kotlin line 36");
        let operations = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 43").java);
        if operations.len() != 1 {
            errors.add(todo!("translate StringTemplateExpression at Kotlin line 45"));
            return;
        };
        if !operation_type_matches(operations.single(), operation, errors) {
            return;
        };
        let expanded = FragmentSpreadCollector::append_reachable_external_fragments(document, fragments_by_name);
        if validate_against_schema(operation, expanded, errors) {
            validate_selections(operation, operations.single(), expanded, errors);
        };
    }

    fn operation_type_matches(&self, op: OperationDefinition, operation: OperationDescriptor, errors: Vec<String>) -> bool {
        let actual = op.operation.unwrap_or_else(|| OperationDefinition::operation::query);
        let expected = todo!("translate WhenExpression at Kotlin line 66");
        if actual != expected {
            errors.add(todo!("translate StringTemplateExpression at Kotlin line 72") + todo!("translate StringTemplateExpression at Kotlin line 73"));
            return false;
        };
        return true;
    }

    fn validate_against_schema(&self, operation: OperationDescriptor, expanded: Document, errors: Vec<String>) -> bool {
        let schema_errors = self.validator.validate_document(self.schema, expanded, todo!("translate LambdaExpression at Kotlin line 85"), Locale::english, QueryComplexityLimits::none).todo!("translate CallExpression at Kotlin line 86");
        schema_errors.todo!("translate CallExpression at Kotlin line 87");
        return schema_errors.is_empty();
    }

    fn validate_selections(&self, operation: OperationDescriptor, op: OperationDefinition, expanded: Document, errors: Vec<String>) {
        let fragments_by_name = expanded.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 99").java).todo!("translate CallExpression at Kotlin line 99");
        let defer_usages = find_defer_usages(op, fragments_by_name);
        if defer_usages.is_not_empty() {
            errors.add("@defer is not allowed in ctx.query or ctx.mutation operations. ".to_owned() + todo!("translate StringTemplateExpression at Kotlin line 104"));
        };
        if !self.forbidden_directive_checker.is_enabled { return };
        let root_type: GraphQLObjectType = todo!("translate WhenExpression at Kotlin line 108").unwrap_or_else(|| return);
        self.forbidden_directive_checker.violations(op, root_type, fragments_by_name).todo!("translate CallExpression at Kotlin line 112");
    }

    fn base_class_name(&self) -> String { todo!("translate WhenExpression at Kotlin line 118") }
}

pub struct GraphQLOperationValidator_Companion {
    filtered_errors: Inferred,
}

impl GraphQLOperationValidator_Companion {
    pub fn new() -> Self {
        Self { filtered_errors: set_of(ValidationErrorType::unused_fragment) }
    }
}
