// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/InternalEngineExceptionTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct InternalEngineExceptionTest {

}

impl InternalEngineExceptionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn prevent_recursive_wrapping(&self) {
        let err = RuntimeException::new();
        let base = todo!("translate CallExpression at Kotlin line 13");
        todo!("translate CallExpression at Kotlin line 17");
    }
}
