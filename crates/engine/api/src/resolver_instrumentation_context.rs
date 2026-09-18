// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/instrumentation/resolver/ResolverInstrumentationContext.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct ResolverInstrumentationContext {
    pub instrumentation: ViaductResolverInstrumentation,
    pub state: InstrumentationState,
}

impl ResolverInstrumentationContext {
    pub fn new(instrumentation: ViaductResolverInstrumentation, state: InstrumentationState) -> Self {
        Self { instrumentation, state }
    }
}
