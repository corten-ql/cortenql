// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/ExecutionSelectionSetContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::engine_selection_set::EngineSelectionSet;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::feature_test::feature_test_default;

// Kotlin line 13
pub trait ExecutionSelectionSetContract {
    fn legacy_resolver_selection_set_preserves_named_fragments(&self) {
        let mut received_selections: Option<EngineSelectionSet> = None;
        todo!("translate CallExpression at Kotlin line 18").todo!("translate CallExpression at Kotlin line 35");
        assert!(require_not_null(received_selections).contains_field("Item".to_owned(), "id".to_owned()));
    }
}
