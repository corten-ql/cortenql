// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/IncrementalExecutionContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine::Engine;
use vd_engine_api::tests::engine_test_module::EngineTestModule;

// Kotlin line 7
pub struct IncrementalExecutionContractTest {

}

impl IncrementalExecutionContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn run_incremental_test(&self, module: EngineTestModule, block: Inferred) -> Inferred { module.run_incremental_engine_test(false, block) }
}
