// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/ParentManagedValueTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::parent_managed_value::ParentManagedValue;
use vd_engine_api::standard_resolution_value::StandardResolutionValue;

// Kotlin line 8
pub struct ParentManagedValueTest {

}

impl ParentManagedValueTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parent_managed_value_throws_when_wrapped_multiple_times(&self) {
        let inner = ParentManagedValue::new(None);
        todo!("translate CallExpression at Kotlin line 12");
    }

    pub fn parent_managed_value_throws_when_wrapping_a_standard_resolution_value(&self) {
        let inner = StandardResolutionValue::new("x".to_owned());
        todo!("translate CallExpression at Kotlin line 20");
    }
}
