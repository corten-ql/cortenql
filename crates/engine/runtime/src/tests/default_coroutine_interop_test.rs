// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/DefaultCoroutineInteropTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 10
pub struct DefaultCoroutineInteropTest {

}

impl DefaultCoroutineInteropTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn returned_future_completes_with_the_block_s_return_value(&self) {
        let executor = Executors::new_single_thread_executor();
        todo!("translate TryExpression at Kotlin line 14");
    }

    pub fn block_runs_on_a_thread_from_the_supplied_executor(&self) {
        let executor_thread_name = "default-coroutine-interop-test-thread".to_owned();
        let executor = Executors::todo!("translate CallExpression at Kotlin line 27");
        todo!("translate TryExpression at Kotlin line 28");
    }
}
