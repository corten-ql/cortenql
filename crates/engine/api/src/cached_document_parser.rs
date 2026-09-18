// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/parse/CachedDocumentParser.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct CachedDocumentParser {
    cache: Inferred,
}

impl CachedDocumentParser {
    pub fn new() -> Self {
        Self { cache: Caffeine::new_builder()::maximum_size(10000)::build()::as_map() }
    }

    pub fn parse_document(&self, document: String) -> Document {
        return self.cache.todo!("translate CallExpression at Kotlin line 24");
    }

    pub fn add_to_cache(&self, document_string: String, document: Document) {
        self.cache.put_if_absent(document_string, document);
    }
}
