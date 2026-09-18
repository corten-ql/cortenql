// Draft only. Source core/shared/graphql/src/testFixtures/kotlin/viaduct/graphql/test/ResultJsonAssertion.kt
use std::collections::{HashMap, HashSet};
use vd_service_api::execution_result::ExecutionResult;

// Kotlin line 10
pub fn assert_json(receiver: GJExecutionResult, expected_json: String) -> Inferred { self.to_specification().assert_json(expected_json) }

// Kotlin line 18
pub fn assert_json(receiver: ExecutionResult, expected_json: String) -> Inferred { self.to_specification().assert_json(expected_json) }

// Kotlin line 23
pub fn assert_json(receiver: HashMap<String, KotlinAny>, expected_json: String) {
    let expected = todo!("translate TryExpression at Kotlin line 24");
    assert_eq!(expected, self);
}

// Kotlin line 32
pub fn mapper() -> ObjectMapper { ObjectMapper::new()::configure(JsonParser::feature::allow_comments, true)::configure(JsonParser::feature::allow_unquoted_field_names, true)::configure(JsonParser::feature::allow_single_quotes, true)::configure(JsonParser::feature::allow_trailing_comma, true) }
