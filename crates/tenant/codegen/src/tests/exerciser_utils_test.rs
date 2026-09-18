// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserUtilsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 9
pub struct ExerciserUtilsTest {
    should_not_run: Inferred,
}

impl ExerciserUtilsTest {
    pub fn new() -> Self {
        Self { should_not_run: todo!("translate LambdaExpression at Kotlin line 16") }
    }

    pub fn with_nested_classes(&self) {
        FailureCollector::new()::todo!("translate CallExpression at Kotlin line 21");
        FailureCollector::new()::todo!("translate CallExpression at Kotlin line 32");
    }

    pub fn with_object_instance(&self) {
        FailureCollector::new()::todo!("translate CallExpression at Kotlin line 41");
        FailureCollector::new()::todo!("translate CallExpression at Kotlin line 53");
    }

    pub fn with_property(&self) {
        FailureCollector::new()::todo!("translate CallExpression at Kotlin line 62");
        FailureCollector::new()::todo!("translate CallExpression at Kotlin line 73");
        FailureCollector::new()::todo!("translate CallExpression at Kotlin line 79");
    }
}

pub struct ExerciserUtilsTest_Outer {

}

impl ExerciserUtilsTest_Outer {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ExerciserUtilsTest_Outer_Inner {
    pub x: i32,
}

impl ExerciserUtilsTest_Outer_Inner {
    pub fn new() -> Self {
        Self { x: 1 }
    }
}
