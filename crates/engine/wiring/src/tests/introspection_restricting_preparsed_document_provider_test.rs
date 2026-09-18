// Draft only. Source core/engine/wiring/src/test/kotlin/viaduct/engine/IntrospectionRestrictingPreparsedDocumentProviderTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 17
pub struct IntrospectionRestrictingPreparsedDocumentProviderTest {
    parser: Inferred,
    no_op_provider: Inferred,
    subject: Inferred,
}

impl IntrospectionRestrictingPreparsedDocumentProviderTest {
    pub fn new() -> Self {
        Self { parser: Parser::new(), no_op_provider: todo!("translate ObjectLiteralExpression at Kotlin line 20"), subject: IntrospectionRestrictingPreparsedDocumentProvider::new(self.no_op_provider) }
    }

    fn parse_query(&self, query: String, operation_name: Option<String>) -> PreparsedDocumentEntry {
        let execution_input = ExecutionInput::new_execution_input()::query(query)::todo!("translate CallExpression at Kotlin line 37")::build();
        return todo!("translate CallExpression at Kotlin line 40");
    }

    pub fn pure_introspection_query_is_allowed(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 50").trim_indent();
        let result = parse_query(query);
        assert!(result.errors.is_empty(), "Pure introspection queries should be allowed".to_owned());
    }

    pub fn mixed_introspection_and_data_query_is_rejected(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 74").trim_indent();
        let result = parse_query(query);
        assert_false(result.errors.is_empty(), "Mixed queries should be rejected".to_owned());
        assert_eq!("Introspective queries cannot select non-introspective fields.".to_owned(), result.errors.first().message);
    }

    pub fn mixed_introspection_in_fragment_and_query_is_rejected(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 96").trim_indent();
        let result = parse_query(query);
        assert_false(result.errors.is_empty(), "Mixed queries with fragments should be rejected".to_owned());
        assert_eq!("Introspective queries cannot select non-introspective fields.".to_owned(), result.errors.first().message);
    }

    pub fn introspection_in_mutation_is_rejected(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 122").trim_indent();
        let result = parse_query(query);
        assert_false(result.errors.is_empty(), "Introspection in mutations should be rejected".to_owned());
        assert_eq!("MUTATION operations cannot introspect the schema.".to_owned(), result.errors.first().message);
    }

    pub fn introspection_in_subscription_is_rejected(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 143").trim_indent();
        let result = parse_query(query);
        assert_false(result.errors.is_empty(), "Introspection in subscriptions should be rejected".to_owned());
        assert_eq!("SUBSCRIPTION operations cannot introspect the schema.".to_owned(), result.errors.first().message);
    }

    pub fn non_introspection_query_passes_through_unchanged(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 164").trim_indent();
        let result = parse_query(query);
        assert!(result.errors.is_empty(), "Non-introspection queries should pass through".to_owned());
    }

    pub fn introspection_with___type_is_detected_as_introspection(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 181").trim_indent();
        let result = parse_query(query);
        assert!(result.errors.is_empty(), "Pure __type introspection should be allowed".to_owned());
    }

    pub fn mixed___type_introspection_and_data_query_is_rejected(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 199").trim_indent();
        let result = parse_query(query);
        assert_false(result.errors.is_empty(), "Mixed __type queries should be rejected".to_owned());
        assert_eq!("Introspective queries cannot select non-introspective fields.".to_owned(), result.errors.first().message);
    }

    pub fn multiple_operations_introspection_query_by_name_is_allowed(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 219").trim_indent();
        let result = parse_query(query, "IntrospectionQuery".to_owned());
        assert!(result.errors.is_empty(), "Named pure introspection query should be allowed".to_owned());
    }

    pub fn multiple_operations_mixed_query_by_name_is_rejected(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 240").trim_indent();
        let result = parse_query(query, "MixedQuery".to_owned());
        assert_false(result.errors.is_empty(), "Named mixed query should be rejected".to_owned());
        assert_eq!("Introspective queries cannot select non-introspective fields.".to_owned(), result.errors.first().message);
    }
}
