// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/CompleteSelectionSetTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::complete_selection_set_options::CompleteSelectionSetOptions;
use vd_engine_api::i_viaduct_instrumentation::IViaductInstrumentation;
use vd_engine_api::i_viaduct_instrumentation::ViaductInstrumentationBase;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::mocks::create_rss;
use vd_engine_api::tests::feature_test::feature_test_default;
use crate::checker_sync_engine_object_data::CheckerSyncEngineObjectData;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::execution_observability_context::ExecutionObservabilityContext;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 29
pub struct CompleteSelectionSetTest {

}

impl CompleteSelectionSetTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn object_typed_completion_with_explicit_target_result(&self) {
        todo!("translate CallExpression at Kotlin line 51").todo!("translate CallExpression at Kotlin line 101");
    }

    pub fn is_field_type_plan_requires_target_result(&self) {
        todo!("translate CallExpression at Kotlin line 109").todo!("translate CallExpression at Kotlin line 147");
    }

    pub fn query_typed_completion_distinguishes_client_and_child_plan_instrumentation(&self) {
        let completions = CopyOnWriteArrayList::new();
        let instrumentation = todo!("translate ObjectLiteralExpression at Kotlin line 167");
        todo!("translate CallExpression at Kotlin line 180").todo!("translate CallExpression at Kotlin line 220");
    }

    pub fn rejects_invalid_target_result_type(&self) {
        todo!("translate CallExpression at Kotlin line 238").todo!("translate CallExpression at Kotlin line 284");
    }

    pub fn rejects_incompatible_target_result_type_for_selection_set(&self) {
        todo!("translate CallExpression at Kotlin line 297").todo!("translate CallExpression at Kotlin line 340");
    }
}
