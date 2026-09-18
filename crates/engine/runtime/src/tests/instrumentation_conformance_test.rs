// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/InstrumentationConformanceTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;

// Kotlin line 11
pub struct InstrumentationConformanceTest {

}

impl InstrumentationConformanceTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn scalar(&self) {
        Conformer::new("type Query { x:Int }".to_owned())::check_instrumentations();
    }

    pub fn enum_(&self) {
        Conformer::new(todo!("translate StringTemplateExpression at Kotlin line 20").trim_indent())::check_instrumentations();
    }

    pub fn list(&self) {
        Conformer::new("type Query { x:[Int] }".to_owned())::check_instrumentations();
    }

    pub fn list_of_scalars(&self) {
        todo!("translate CallExpression at Kotlin line 36");
    }

    pub fn object(&self) {
        Conformer::new(todo!("translate StringTemplateExpression at Kotlin line 47").trim_indent())::check_instrumentations();
    }

    pub fn list_of_object(&self) {
        todo!("translate CallExpression at Kotlin line 56");
    }

    fn check_instrumentations(&self) -> Inferred { Arb::viaduct_execution_input(schema)::check_all() }
}
