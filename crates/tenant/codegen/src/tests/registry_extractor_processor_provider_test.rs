// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/ksp/RegistryExtractorProcessorProviderTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct RegistryExtractorProcessorProviderTest {

}

impl RegistryExtractorProcessorProviderTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_returns_a_registry_extractor_processor(&self) {
        let logger = RecordingKspLogger::new();
        let code_generator = RecordingCodeGenerator::new();
        let environment = fake_environment(logger, code_generator);
        let provider = RegistryExtractorProcessorProvider::new();
        let processor = provider.create(environment);
        assert_not_null(processor);
        assert!(todo!("translate IsExpression at Kotlin line 20"), todo!("translate StringTemplateExpression at Kotlin line 21"));
    }
}

// Kotlin line 26
fn fake_environment(logger: RecordingKspLogger, code_generator: RecordingCodeGenerator) -> SymbolProcessorEnvironment {
    return SymbolProcessorEnvironment::new(HashMap::new(), KotlinVersion::new(1, 9), code_generator, logger);
}
