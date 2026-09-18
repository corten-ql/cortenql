// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/ksp/RegistryExtractorProcessorProvider.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct RegistryExtractorProcessorProvider {

}

impl RegistryExtractorProcessorProvider {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create(&self, environment: SymbolProcessorEnvironment) -> SymbolProcessor {
        return RegistryExtractorProcessor::new(environment);
    }
}
