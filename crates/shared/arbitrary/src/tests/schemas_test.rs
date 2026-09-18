// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/SchemasTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct SchemasTest {

}

impl SchemasTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn directives_by_location_empty(&self) {
        let schemas = Schemas::new("type Query { x: Int }".to_owned().as_schema);
        vec![Directives::one_of_directive, Directives::skip_directive, Directives::include_directive, Directives::deprecated_directive].todo!("translate CallExpression at Kotlin line 19");
    }

    pub fn directives_by_location_custom(&self) {
        let schemas = Schemas::new(todo!("translate StringTemplateExpression at Kotlin line 29").trim_indent().as_schema);
        todo!("translate PostfixExpression at Kotlin line 35").todo!("translate CallExpression at Kotlin line 35");
        todo!("translate PostfixExpression at Kotlin line 36").todo!("translate CallExpression at Kotlin line 36");
        todo!("translate PostfixExpression at Kotlin line 37").todo!("translate CallExpression at Kotlin line 37");
    }
}
