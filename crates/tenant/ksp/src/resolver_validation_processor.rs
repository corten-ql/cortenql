// Draft only. Source core/tenant/ksp/src/main/kotlin/viaduct/ksp/validation/ResolverValidationProcessor.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub trait ResolverValidationProcessor {
    fn create(&self, environment: SymbolProcessorEnvironment) -> SymbolProcessor {
        return ResolverSelectionSetProcessor::new(environment);
    }
}
