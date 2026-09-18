// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/spi/NaiveCodeInjectorTests.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct NaiveCodeInjectorTests {
    subject: Inferred,
}

impl NaiveCodeInjectorTests {
    pub fn new() -> Self {
        Self { subject: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 9") }
    }

    pub fn when_good_fixture_then_succeed(&self) {
        let result = self.subject.get_provider(todo!("translate ClassLiteralExpression at Kotlin line 13").java).get().should_be_instance_of();
        assert_eq!(1, result.f);
    }

    pub fn when_constructor_is_inaccessible_then_fail(&self) {
        todo!("translate CallExpression at Kotlin line 19");
    }

    pub fn when_no_no_arg_constructor_then_fail(&self) {
        todo!("translate CallExpression at Kotlin line 24");
    }

    pub fn when_interface_then_fail(&self) {
        todo!("translate CallExpression at Kotlin line 29");
    }

    pub fn when_constructor_cache_is_broken_then_fail(&self) {
        self.subject.constructor_cache.todo!("translate CallExpression at Kotlin line 34");
        todo!("translate CallExpression at Kotlin line 37");
    }
}
