// Draft only. Source core/shared/graphql/src/testFixtures/kotlin/viaduct/graphql/test/ExecutionResultAssertions.kt
use std::collections::{HashMap, HashSet};
use vd_shared_invariants::failure_collector::FailureCollector;
use vd_service_api::execution_result::ExecutionResult;

// Kotlin line 10
pub fn assert_equals(receiver: GJExecutionResult, map_fn: QueryResultBuilderFn) -> Inferred { assert_eq!(query_result_map(map_fn), self.to_specification()) }

// Kotlin line 39
pub fn assert_matches(receiver: GJExecutionResult, template_fn: QueryResultBuilderFn) -> Inferred { self.to_specification().assert_matches(template_fn) }

// Kotlin line 62
pub fn assert_has_error(receiver: GJExecutionResult, expected_sub_message: String) -> Inferred { self.to_specification().assert_has_error(expected_sub_message) }

// Kotlin line 72
pub fn assert_equals(receiver: ExecutionResult, map_fn: QueryResultBuilderFn) -> Inferred { assert_eq!(query_result_map(map_fn), self.to_specification()) }

// Kotlin line 78
pub fn assert_matches(receiver: ExecutionResult, template_fn: QueryResultBuilderFn) -> Inferred { self.to_specification().assert_matches(template_fn) }

// Kotlin line 83
pub fn assert_has_error(receiver: ExecutionResult, expected_sub_message: String) -> Inferred { self.to_specification().assert_has_error(expected_sub_message) }

// Kotlin line 88
pub fn assert_has_error(receiver: HashMap<String, Option<KotlinAny>>, expected_sub_message: String) {
    let errors = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 90");
    assert_not_null(errors, format!("Expected errors but found none. Result: {}", this));
    let non_null_errors = check_not_null(errors);
    assert!(non_null_errors.is_not_empty(), format!("Expected errors but errors list was empty. Result: {}", this));
    let error_messages = non_null_errors.todo!("translate CallExpression at Kotlin line 96");
    assert!(error_messages.todo!("translate CallExpression at Kotlin line 101"), format!("Expected error message containing '{}' but found: {}", expected_sub_message, error_messages));
}

// Kotlin line 106
pub type QueryResultBuilderFn = Inferred;

// Kotlin line 112
pub fn query_result_map(build_action: Inferred) -> HashMap<String, Option<KotlinAny>> { QueryResultMapBuilder::new()::apply(build_action)::build() }

// Kotlin line 121
pub struct QueryResultMapBuilder {
    map: Inferred,
}

impl QueryResultMapBuilder {
    pub fn new() -> Self {
        Self { map: HashMap::new() }
    }

    pub fn to(&self, value: Option<KotlinAny>) {
        self.map[self] = value;
    }

    pub fn to(&self, value: QueryResultBuilderFn) {
        self.map[self] = query_result_map(value);
    }

    pub fn to(&self, values: Vec<QueryResultBuilderFn>) {
        self.map[self] = values.todo!("translate CallExpression at Kotlin line 145");
    }

    pub fn build(&self) -> HashMap<String, Option<KotlinAny>> { self.map }
}

// Kotlin line 156
pub fn find_failed_matches(receiver: HashMap<KotlinAny, KotlinAny>, template_fn: QueryResultBuilderFn) -> Inferred { FailureCollector::new()::route_matcher(query_result_map(template_fn), self) }

// Kotlin line 159
pub fn assert_matches(receiver: HashMap<KotlinAny, KotlinAny>, template_fn: QueryResultBuilderFn) -> Inferred { self.find_failed_matches(template_fn).assert_empty() }

// Kotlin line 162
fn route_matcher(receiver: FailureCollector, template: Option<KotlinAny>, actual: Option<KotlinAny>) -> FailureCollector { todo!("translate CallExpression at Kotlin line 166") }

// Kotlin line 176
fn matches(receiver: FailureCollector, template: HashMap<KotlinAny, KotlinAny>, actual: Option<KotlinAny>, collector: FailureCollector) -> FailureCollector {
    collector.todo!("translate CallExpression at Kotlin line 181");
    return self;
}

// Kotlin line 194
fn matches_list(receiver: FailureCollector, template: Vec<KotlinAny>, actual: Option<KotlinAny>, collector: FailureCollector) -> FailureCollector { todo!("translate CallExpression at Kotlin line 199") }

// Kotlin line 211
fn matches_regex(receiver: FailureCollector, reg_ex: String, actual: Option<KotlinAny>, collector: FailureCollector) -> FailureCollector { todo!("translate CallExpression at Kotlin line 216") }
