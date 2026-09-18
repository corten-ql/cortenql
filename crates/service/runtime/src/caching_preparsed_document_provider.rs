// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/CachingPreparsedDocumentProvider.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct CachingPreparsedDocumentProvider {
    cache: Cache<String, PreparsedDocumentEntry>,
}

impl CachingPreparsedDocumentProvider {
    pub fn new() -> Self {
        Self { cache: Caffeine::new_builder()::maximum_size(10000)::build() }
    }

    pub fn get_document_async(&self, execution_input: ExecutionInput, compute_function: Function<ExecutionInput, PreparsedDocumentEntry>) -> CompletableFuture<Option<PreparsedDocumentEntry>> { CompletableFuture::completed_future(self.cache.todo!("translate CallExpression at Kotlin line 23")) }
}
