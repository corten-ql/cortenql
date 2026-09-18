// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/validation/ValidatorTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct ValidatorTest {
    any_test_cases: Vec<Option<KotlinAny>>,
}

impl ValidatorTest {
    pub fn new() -> Self {
        Self { any_test_cases: vec![None, IllegalArgumentException::new(), "".to_owned(), "string".to_owned(), 0, 42, Validator] }
    }

    pub fn unvalidated(&self) {
        self.any_test_cases.todo!("translate CallExpression at Kotlin line 22");
    }

    pub fn invalid(&self) {
        self.any_test_cases.todo!("translate CallExpression at Kotlin line 31");
    }

    pub fn flatten(&self) {
        todo!("translate Class at Kotlin line 40");
        let validators = todo!("translate CallExpression at Kotlin line 48");
        validators.flatten().validate(42);
        assert!(validators.todo!("translate CallExpression at Kotlin line 51"));
    }

    pub fn flatten_first_failure(&self) {
        todo!("translate CallExpression at Kotlin line 57");
        todo!("translate CallExpression at Kotlin line 64");
        todo!("translate CallExpression at Kotlin line 71");
    }

    pub fn flatten_empty(&self) {
        let validators = vec![];
        let flattened = validators.flatten();
        todo!("translate CallExpression at Kotlin line 83");
    }
}
