// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/StandardResolutionValueTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::standard_resolution_value::StandardResolutionValue;

// Kotlin line 7
pub struct StandardResolutionValueTest {

}

impl StandardResolutionValueTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn standard_resolution_value_throws_when_wrapped_multiple_times(&self) {
        let inner = StandardResolutionValue::new(None);
        todo!("translate CallExpression at Kotlin line 11");
    }
}
