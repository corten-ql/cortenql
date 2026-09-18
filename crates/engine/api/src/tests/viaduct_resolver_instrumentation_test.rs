// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/instrumentation/resolver/ViaductResolverInstrumentationTest.kt
use std::collections::{HashMap, HashSet};
use crate::resolver_metadata::ResolverMetadata;

// Kotlin line 12
pub struct ViaductResolverInstrumentationTest {

}

impl ViaductResolverInstrumentationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn default_instrumentation_returns_default_state(&self) {
        let parameters = ViaductResolverInstrumentation::CreateInstrumentationStateParameters::new();
        let state = ViaductResolverInstrumentation::default::create_instrumentation_state(parameters);
        assert_eq!(ViaductResolverInstrumentation::default_instrumentation_state, state);
    }

    pub fn default_instrumentation_executes_resolver_function(&self) { todo!("translate CallExpression at Kotlin line 24") }

    pub fn default_instrumentation_accepts_batch_notifications_without_overrides(&self) {
        let metadata = ResolverMetadata::for_mock("TestResolver".to_owned());
        todo!("translate CallExpression at Kotlin line 40");
    }

    pub fn default_instrumentation_returns_noop_fetch_selection_instrumentation(&self) {
        ViaductResolverInstrumentation::default::begin_fetch_selection(ViaductResolverInstrumentation::InstrumentFetchSelectionParameters::new("testField".to_owned()), None)::finish(None);
    }
}
