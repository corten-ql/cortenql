// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/ksp/RegistryExtractorProcessor.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 10
pub struct RegistryExtractorProcessor {
    pub environment: SymbolProcessorEnvironment,
    code_generator: CodeGenerator,
    logger: KSPLogger,
    json_codec: Inferred,
    generated: bool,
}

impl RegistryExtractorProcessor {
    pub fn new(environment: SymbolProcessorEnvironment) -> Self {
        Self { environment, code_generator: environment.code_generator, logger: environment.logger, json_codec: ResolverParamsJsonCodec::new(), generated: false }
    }

    pub fn process(&self, resolver: Resolver) -> Vec<KSAnnotated> {
        if self.generated {
            self.logger.logging_registry_extractor("Skipping because output was already generated".to_owned());
            return vec![];
        };
        let descriptors_by_file = ResolverParamsExtractor::new(resolver, self.logger)::extract_by_file();
        let writer = ResolverDescriptorProcessor::new(self.code_generator, self.json_codec);
        let mut written_count = 0;
        todo!("translate ForExpression at Kotlin line 47");
        self.logger.logging_registry_extractor("Generated {} registry descriptor file(s)".to_owned(), written_count);
        self.generated = true;
        return vec![];
    }
}
