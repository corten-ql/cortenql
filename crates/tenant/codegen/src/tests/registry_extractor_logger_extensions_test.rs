// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/ksp/RegistryExtractorLoggerExtensionsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct RegistryExtractorLoggerExtensionsTest {

}

impl RegistryExtractorLoggerExtensionsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn logging_formats_placeholders(&self) {
        let logger = RecordingKspLogger::new();
        logger.logging_registry_extractor("Hello {}, {}".to_owned(), "A".to_owned(), "B".to_owned());
        assert_eq!("[RegistryExtractor] Hello A, B".to_owned(), logger.loggings.single());
    }

    pub fn warn_preserves_unmatched_placeholders(&self) {
        let logger = RecordingKspLogger::new();
        logger.warn_registry_extractor("Hello {} {} {}".to_owned(), "A".to_owned());
        assert_eq!("[RegistryExtractor] Hello A {} {}".to_owned(), logger.warns.single());
    }

    pub fn error_appends_extra_args(&self) {
        let logger = RecordingKspLogger::new();
        logger.error_registry_extractor("Only {}".to_owned(), "one".to_owned(), "two".to_owned(), "three".to_owned());
        assert_eq!("[RegistryExtractor] Only one [extra args: two, three]".to_owned(), logger.errors.single());
    }

    pub fn logging_renders_null_values(&self) {
        let logger = RecordingKspLogger::new();
        logger.logging_registry_extractor("Value is {}".to_owned(), None);
        assert_eq!("[RegistryExtractor] Value is null".to_owned(), logger.loggings.single());
    }

    pub fn error_renders_throwable_with_type_and_message(&self) {
        let logger = RecordingKspLogger::new();
        logger.error_registry_extractor("Failure: {}".to_owned(), IllegalStateException::new("boom".to_owned()));
        assert_eq!("[RegistryExtractor] Failure: java.lang.IllegalStateException: boom".to_owned(), logger.errors.single());
    }
}
