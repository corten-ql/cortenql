// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/ArbitraryEngineSelectionSetImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use crate::tests::kotest_property_base::KotestPropertyBase;
use vd_engine_runtime::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
use vd_engine_runtime::engine_selection_set_impl::EngineSelectionSetImpl;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 17
pub struct ArbitraryEngineSelectionSetImplTest {

}

impl ArbitraryEngineSelectionSetImplTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn arbitrary_selection_sets_can_be_fully_traversed(&self) { todo!("translate CallExpression at Kotlin line 20") }

    fn traverse_selection_set(&self, ess: EngineSelectionSetImpl) {
        todo!("translate ForExpression at Kotlin line 44");
    }
}
