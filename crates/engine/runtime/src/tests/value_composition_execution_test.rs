// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ValueCompositionExecutionTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::thread_local_coroutine_context_manager::current_request_parent_job_or_null;
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::execution_input::ExecutionInput;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::feature_test::feature_test_default;
use vd_engine_api::tests::feature_test::fetch_as;

// Kotlin line 31
pub struct ValueCompositionExecutionTest {

}

impl ValueCompositionExecutionTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn fixture(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 60") }

    pub fn cancelling_pending_composition_preserves_another_request_s_response_and_cleanup(&self, mat: bool) {
// REVIEW excluded engine selector:         let config = EngineConfiguration::feature_test_default::copy(if mat { MockFlagManager::create(FlagManager::flags::enable_mat_resolution) } else { MockFlagManager::disabled });
        fixture().todo!("translate CallExpression at Kotlin line 91");
    }
}

pub struct ValueCompositionExecutionTest_Request {
    pub ready: Inferred,
    pub release: Inferred,
    pub parents: Inferred,
    pub exits: Inferred,
    starts: Inferred,
}

impl ValueCompositionExecutionTest_Request {
    pub fn new() -> Self {
        Self { ready: CompletableDeferred::new(), release: CompletableDeferred::new(), parents: ConcurrentHashMap::new_key_set(), exits: AtomicInteger::new(), starts: AtomicInteger::new() }
    }

    pub async fn pending(&self, value: i32) -> i32 {
        self.parents.add(require_not_null(current_request_parent_job_or_null()));
        if self.starts.increment_and_get() == 3 { self.ready.complete(Unit) };
        todo!("translate TryExpression at Kotlin line 43");
    }

    pub async fn assert_drained(&self) {
        self.parents.single().join();
        assert_false(self.parents.single().children.any());
        assert_eq!(3, self.exits.get());
    }
}
