// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/CheckerResultContextTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct CheckerResultContextTest {

}

impl CheckerResultContextTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn field_directives_defaults_to_null(&self) {
        assert_null(CheckerResultContext::new()::field_directives);
    }

    pub fn field_directives_preserves_provided_directive_context(&self) {
        let directives = todo!("translate ObjectLiteralExpression at Kotlin line 17");
        let context = CheckerResultContext::new(directives);
        let field_directives = todo!("translate PostfixExpression at Kotlin line 28");
        assert_same(directives, field_directives);
        assert!(field_directives.has_directive("testDirective".to_owned()));
        assert!(field_directives.todo!("translate CallExpression at Kotlin line 32"));
        assert_false(field_directives.has_directive("unknownDirective".to_owned()));
    }
}
