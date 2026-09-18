// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/test/ResultJsonAssertionTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct ResultJsonAssertionTest {

}

impl ResultJsonAssertionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn map_assert_json_throws_illegal_argument_exception_for_invalid_json(&self) {
        let map = map_of(todo!("translate BinaryExpression at Kotlin line 10"));
        let exception = todo!("translate CallExpression at Kotlin line 12");
        assert_eq!("Cannot parse expected JSON".to_owned(), exception.message);
    }

    pub fn map_assert_json_succeeds_for_matching_content(&self) {
        let map = map_of(todo!("translate BinaryExpression at Kotlin line 20"));
        map.assert_json(todo!("translate StringTemplateExpression at Kotlin line 22"));
    }

    pub fn map_assert_json_throws_assertion_error_for_non_matching_content(&self) {
        let map = map_of(todo!("translate BinaryExpression at Kotlin line 27"));
        todo!("translate CallExpression at Kotlin line 29");
    }
}
