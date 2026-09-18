// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/test/HasErrorTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct HasErrorTest {

}

impl HasErrorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn assert_has_error_success_cases(&self) {
        map_of(todo!("translate BinaryExpression at Kotlin line 10")).assert_has_error("Database".to_owned());
        map_of(todo!("translate BinaryExpression at Kotlin line 15")).assert_has_error("Validation".to_owned());
        map_of(todo!("translate BinaryExpression at Kotlin line 23")).assert_has_error("timeout".to_owned());
        map_of(todo!("translate BinaryExpression at Kotlin line 30")).assert_has_error("authentication".to_owned());
    }

    pub fn assert_has_error_failure_cases(&self) {
        todo!("translate CallExpression at Kotlin line 37");
        todo!("translate CallExpression at Kotlin line 42");
        todo!("translate CallExpression at Kotlin line 47");
        todo!("translate CallExpression at Kotlin line 52");
        todo!("translate CallExpression at Kotlin line 58");
    }
}
