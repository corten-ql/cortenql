// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/test/AssertMatchesTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct AssertMatchesTest {

}

impl AssertMatchesTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn subject(&self, actual_value: Option<KotlinAny>) -> Inferred { map_of(todo!("translate BinaryExpression at Kotlin line 8")) }

    pub fn null_pattern_matches_null_value(&self) {
        subject(None).assert_matches(todo!("translate LambdaExpression at Kotlin line 12"));
    }

    pub fn null_pattern_does_not_match_non_null_value(&self) {
        let assertion_failures = subject("nope".to_owned()).find_failed_matches(todo!("translate LambdaExpression at Kotlin line 17"));
        subject(assertion_failures).assert_matches(todo!("translate LambdaExpression at Kotlin line 21"));
    }

    pub fn string_regex_matches_various_types(&self) {
        let actual = subject(vec![13420, "Hello!".to_owned(), true, false]);
        actual.assert_matches(todo!("translate LambdaExpression at Kotlin line 28"));
    }

    pub fn string_regex_fails_against_various_types(&self) {
        let actual = subject(vec![999, "Goodbye".to_owned(), 42.5]);
        let assertion_failures = actual.find_failed_matches(todo!("translate LambdaExpression at Kotlin line 35"));
        subject(assertion_failures).assert_matches(todo!("translate LambdaExpression at Kotlin line 38"));
    }

    pub fn map_pattern_matches_nested_values(&self) {
        let actual = subject(map_of(todo!("translate BinaryExpression at Kotlin line 49"), todo!("translate BinaryExpression at Kotlin line 49"), todo!("translate BinaryExpression at Kotlin line 49")));
        actual.assert_matches(todo!("translate LambdaExpression at Kotlin line 50"));
    }

    pub fn list_of_mixed_maps_with_nested_structure_fails_with_context(&self) {
        let actual = subject(vec![map_of(todo!("translate BinaryExpression at Kotlin line 64"), todo!("translate BinaryExpression at Kotlin line 64")), map_of(todo!("translate BinaryExpression at Kotlin line 65"), todo!("translate BinaryExpression at Kotlin line 65"))]);
        let assertion_failures = actual.find_failed_matches(todo!("translate LambdaExpression at Kotlin line 69"));
        subject(assertion_failures).assert_matches(todo!("translate LambdaExpression at Kotlin line 86"));
    }

    pub fn type_mismatch_scenarios_fail_as_expected(&self) {
        let test_cases = vec![123, "hello".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 99")), 42];
        let actual = subject(test_cases);
        let assertion_failures = actual.find_failed_matches(todo!("translate LambdaExpression at Kotlin line 104"));
        subject(assertion_failures).assert_matches(todo!("translate LambdaExpression at Kotlin line 114"));
    }

    pub fn unsupported_template_type_throws_illegal_argument_exception(&self) {
        let actual = subject("test".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 128");
        assert!(todo!("translate PostfixExpression at Kotlin line 134").contains("Template contained bad subtemplate".to_owned()));
    }

    pub fn critical_edge_cases_for_pattern_matching(&self) {
        let test_cases = vec![HashMap::new(), vec![], map_of(todo!("translate BinaryExpression at Kotlin line 144"), todo!("translate BinaryExpression at Kotlin line 144"), todo!("translate BinaryExpression at Kotlin line 144")), map_of(todo!("translate BinaryExpression at Kotlin line 145")), vec!["one".to_owned(), "two".to_owned()], None];
        let actual = subject(test_cases);
        let assertion_failures = actual.find_failed_matches(todo!("translate LambdaExpression at Kotlin line 153"));
        subject(assertion_failures).assert_matches(todo!("translate LambdaExpression at Kotlin line 171"));
    }
}
